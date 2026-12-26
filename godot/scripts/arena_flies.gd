extends Control

const ARENA_SIZE := Vector2(900.0, 650.0)
const ARENA_RECT := Rect2(Vector2.ZERO, ARENA_SIZE)
# Koordinat dan sisi graf dari rust/src/types.rs. Batas gerak dari flies/arena.rs.
const GRAPH_NODES := [
	Vector2(140, 120), Vector2(450, 110), Vector2(200, 340),
	Vector2(740, 180), Vector2(480, 500), Vector2(760, 480),
]
const GRAPH_LABELS := ["A", "B", "C", "D", "E", "F"]
const GRAPH_EDGES := [
	Vector2i(0, 1), Vector2i(0, 2), Vector2i(1, 2), Vector2i(1, 3),
	Vector2i(2, 4), Vector2i(3, 4), Vector2i(3, 5), Vector2i(4, 5),
]
const MOVEMENT_BOUNDS := Rect2(32, 32, 836, 586)
# Parameter FOV dari rust/src/flies/fov.rs.
const FRONT_FOV := Vector2(160.0, 55.0)
const REAR_FOV := Vector2(55.0, 60.0)

const FLY_TEXTURE := preload("res://assets/flying-fly.png")
const FRAME_SIZE := Vector2(32, 32)
const FRAME_COUNT := 8
const FRAME_RATE := 12.0

@export var tabletop_style: StyleBox
@export var fruit_position := Vector2(450, 325)
@export_range(0.0, 250.0, 1.0) var cursor_sensor_radius := 95.0

var _flies: Array[Dictionary] = []
var _headings: Dictionary = {}
var _active_fruit := ""
var _show_overlay := false
var _paused := false
var _cursor := Vector2.INF
var _animation_time := 0.0
var _animation_frame := 0


func _ready() -> void:
	resized.connect(queue_redraw)


## Terima Dictionary hasil JSON.parse_string(GameBridge.get_snapshot_json()).
func apply_snapshot(snapshot: Dictionary) -> void:
	_flies.clear()
	var headings := {}
	var entries: Variant = snapshot.get("flies", [])
	if entries is Array:
		for entry: Variant in entries:
			if not (entry is Dictionary and entry.get("pos") is Dictionary):
				continue
			_flies.append(entry)
			var id := int(entry.get("id", 0))
			var velocity := _read_vector(entry.get("vel"), Vector2.ZERO)
			if velocity.length_squared() > 0.000001:
				headings[id] = velocity.normalized()
			elif _headings.has(id):
				headings[id] = _headings[id]
	_headings = headings

	var slot: Variant = snapshot.get("slot", {})
	var fruit: Variant = slot.get("active_fruit") if slot is Dictionary else null
	_active_fruit = str(fruit) if fruit is String else ""
	var tool: Variant = snapshot.get("tool", {})
	_cursor = _read_vector(tool.get("pos"), Vector2.INF) if tool is Dictionary else Vector2.INF
	_show_overlay = bool(snapshot.get("show_overlay", false))
	_paused = bool(snapshot.get("paused", false))
	queue_redraw()


## Ubah koordinat lokal Control ke koordinat Rust. Hasil null berada di luar arena.
func to_arena_position(local_position: Vector2) -> Variant:
	var view_scale := _arena_scale()
	if view_scale <= 0.0:
		return null
	var point := (local_position - _arena_offset(view_scale)) / view_scale
	return point if ARENA_RECT.has_point(point) else null


func _process(delta: float) -> void:
	if _paused or _flies.is_empty():
		return
	_animation_time = fposmod(_animation_time + delta, float(FRAME_COUNT) / FRAME_RATE)
	var frame := int(_animation_time * FRAME_RATE)
	if frame != _animation_frame:
		_animation_frame = frame
		queue_redraw()


func _draw() -> void:
	var view_scale := _arena_scale()
	if view_scale <= 0.0:
		return
	draw_set_transform(_arena_offset(view_scale), 0.0, Vector2.ONE * view_scale)
	_draw_table()
	if _show_overlay:
		_draw_graph()
		_draw_fov(_focused_fly())
	_draw_fruit()
	if _show_overlay and ARENA_RECT.has_point(_cursor):
		draw_arc(_cursor, cursor_sensor_radius, 0.0, TAU, 48, Color("ffe8aa"), 1.5, true)
		draw_circle(_cursor, 3.0, Color("fff1c7"))
	for fly in _flies:
		_draw_fly(fly)


func _arena_scale() -> float:
	return minf(size.x / ARENA_SIZE.x, size.y / ARENA_SIZE.y)


func _arena_offset(view_scale: float) -> Vector2:
	return (size - ARENA_SIZE * view_scale) * 0.5


func _draw_table() -> void:
	draw_style_box(tabletop_style, ARENA_RECT.grow(-9.0))
	for y in [130.0, 257.0, 390.0, 516.0]:
		draw_line(Vector2(17, y), Vector2(883, y), Color(0.29, 0.15, 0.08, 0.16), 2.0)
		draw_line(Vector2(17, y + 2.0), Vector2(883, y + 2.0), Color(1.0, 0.8, 0.55, 0.13))
	for i in range(20):
		var start := Vector2(33.0 + float((i * 199) % 662), 47.0 + i * 29.0)
		var end := start + Vector2(18.0 + float((i * 43) % 126), 0.0)
		draw_line(start, end, Color(0.28, 0.14, 0.09, 0.1), 2.0)


func _draw_graph() -> void:
	draw_rect(MOVEMENT_BOUNDS, Color(1.0, 0.92, 0.73, 0.3), false, 1.0)
	for edge: Vector2i in GRAPH_EDGES:
		draw_dashed_line(GRAPH_NODES[edge.x], GRAPH_NODES[edge.y], Color(1, 0.92, 0.73, 0.35), 1.0, 8.0)
	for i in range(GRAPH_NODES.size()):
		var pos: Vector2 = GRAPH_NODES[i]
		draw_circle(pos, 11.0, Color("573a2e"), true, -1.0, true)
		draw_string(ThemeDB.fallback_font, pos + Vector2(-4.0, 5.0), GRAPH_LABELS[i],
			HORIZONTAL_ALIGNMENT_LEFT, -1.0, 13, Color("ffe6bb"))


func _focused_fly() -> Dictionary:
	var closest := {}
	var distance_sq := INF
	if not ARENA_RECT.has_point(_cursor):
		return _flies[0] if not _flies.is_empty() else closest
	for fly in _flies:
		var pos := _read_vector(fly.get("pos"), Vector2.ZERO)
		var candidate := pos.distance_squared_to(_cursor)
		if candidate < distance_sq:
			closest = fly
			distance_sq = candidate
	return closest


func _draw_fov(fly: Dictionary) -> void:
	if fly.is_empty():
		return
	var pos := _read_vector(fly.get("pos"), Vector2.ZERO)
	var target := int(fly.get("target_node", -1))
	var heading := Vector2.RIGHT
	if target >= 0 and target < GRAPH_NODES.size():
		var target_pos: Vector2 = GRAPH_NODES[target]
		draw_dashed_line(pos, target_pos, Color("fff0a1"), 2.0, 6.0)
		if not pos.is_equal_approx(target_pos):
			heading = pos.direction_to(target_pos)
	heading = _headings.get(int(fly.get("id", 0)), heading)
	_draw_sector(pos, heading.angle(), FRONT_FOV, Color("72ece2"))
	_draw_sector(pos, heading.angle() + PI, REAR_FOV, Color("ffce92"))


func _draw_sector(center: Vector2, angle: float, cone: Vector2, color: Color) -> void:
	var half_angle := deg_to_rad(cone.y)
	var points := PackedVector2Array([center])
	for i in range(25):
		var ray := angle + lerpf(-half_angle, half_angle, float(i) / 24.0)
		points.append(center + Vector2.from_angle(ray) * cone.x)
	var fill := color
	fill.a = 0.18
	draw_colored_polygon(points, fill)
	points.append(center)
	color.a = 0.7
	draw_polyline(points, color, 1.3, true)


func _draw_fruit() -> void:
	if _active_fruit.is_empty():
		return
	var pos := fruit_position
	draw_circle(pos + Vector2(2, 5), 32.0, Color(0.24, 0.12, 0.05, 0.24), true, -1.0, true)
	draw_circle(pos, 31.0, Color("fff1d2"), true, -1.0, true)
	draw_circle(pos, 24.0, Color("efd9b7"), true, -1.0, true)
	match _active_fruit:
		"Banana":
			var center := pos + Vector2(0, -6)
			draw_arc(center, 15.0, 0.13, 2.85, 25, Color("e4a634"), 10.0, true)
			draw_arc(center, 16.5, 0.20, 2.73, 25, Color("ffe27c"), 5.0, true)
		"Mango":
			draw_circle(pos + Vector2(-4, 3), 14.0, Color("e99935"), true, -1.0, true)
			draw_circle(pos + Vector2(4, 2), 13.0, Color("ffc254"), true, -1.0, true)
			draw_line(pos + Vector2(4, -9), pos + Vector2(12, -16), Color("4a7c46"), 4.0, true)
		"Watermelon":
			var center := pos + Vector2(0, -7)
			draw_circle(center + Vector2(0, 6), 16.0, Color("5c994f"), true, -1.0, true)
			draw_circle(center + Vector2(0, 4), 13.0, Color("ee7770"), true, -1.0, true)
			for seed in [Vector2(-5, 2), Vector2(5, 2), Vector2(0, 9)]:
				draw_circle(center + seed, 1.6, Color("63302f"))


func _draw_fly(fly: Dictionary) -> void:
	var pos := _read_vector(fly.get("pos"), Vector2.ZERO)
	var id := int(fly.get("id", 0))
	var sprite_size := 46.0
	var tint := Color.WHITE
	var health_color := Color("c4e88f")
	match str(fly.get("tier", "Black")):
		"Fruit":
			sprite_size = 58.0
			tint = Color("adf0a1")
			health_color = Color("91dc9a")
		"Mutant":
			sprite_size = 73.0
			tint = Color("f3b7ff")
			health_color = Color("e6abf0")
	var resting := str(fly.get("state", "")) == "Resting"
	var frame := 0 if resting else posmod(_animation_frame + id, FRAME_COUNT)
	var src := Rect2(Vector2(frame % 4, floori(float(frame) / 4.0)) * FRAME_SIZE, FRAME_SIZE)
	var sprite_rect := Rect2(pos - Vector2.ONE * sprite_size * 0.5, Vector2.ONE * sprite_size)
	draw_circle(pos + Vector2(3, 6), sprite_size * 0.22, Color(0.26, 0.13, 0.09, 0.2), true, -1.0, true)
	draw_texture_rect_region(FLY_TEXTURE, sprite_rect, src, tint)
	var width := sprite_size * 0.66
	var bar := Rect2(pos + Vector2(-width * 0.5, -sprite_size * 0.38), Vector2(width, 5.0))
	var hp := float(fly.get("hp", 0))
	var max_hp := maxf(1.0, float(fly.get("max_hp", 1)))
	draw_rect(bar.grow(1.0), Color("3d2924"))
	bar.size.x *= clampf(hp / max_hp, 0.0, 1.0)
	draw_rect(bar, health_color)
	if _show_overlay:
		_draw_velocity(pos, _read_vector(fly.get("vel"), Vector2.ZERO), sprite_size * 0.3)


func _draw_velocity(pos: Vector2, velocity: Vector2, base_length: float) -> void:
	if velocity.length_squared() <= 0.000001:
		return
	var direction := velocity.normalized()
	var start := pos + direction * base_length
	var tip := start + direction * clampf(velocity.length() * 0.19, 15.0, 56.0)
	var color := Color("a8f3e6")
	draw_line(start, tip, color, 2.0, true)
	draw_line(tip, tip - direction.rotated(0.48) * 8.0, color, 2.0, true)
	draw_line(tip, tip - direction.rotated(-0.48) * 8.0, color, 2.0, true)


func _read_vector(value: Variant, fallback: Vector2) -> Vector2:
	if value is Dictionary:
		return Vector2(float(value.get("x", fallback.x)), float(value.get("y", fallback.y)))
	return fallback
