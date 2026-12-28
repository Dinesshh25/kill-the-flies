extends PanelContainer

signal roll_requested()
signal buy_upgrade_requested(kind: String)
signal buy_tool_requested(kind: String)
signal select_tool_requested(kind: String)

const FRUIT_LABELS := {
	"Banana": "Pisang",
	"Mango": "Mangga",
	"Watermelon": "Semangka",
}

const FRUIT_COLORS := {
	"Banana": Color(0.95, 0.8, 0.28, 1.0),
	"Mango": Color(0.95, 0.58, 0.22, 1.0),
	"Watermelon": Color(0.92, 0.42, 0.4, 1.0),
}

const OUTCOME_LABELS := {
	"AllDifferentHighest": "3 Beda (Buah Tertinggi)",
	"TwoOfAKindPower": "2 Sama (Efek Power)",
	"ThreeOfAKindMutation": "3 Sama (MUTASI 2x Koin)",
}

const TOOL_LABELS := {
	"Hand": "Tangan",
	"Swatter": "Pemukul Lalat",
	"Spray": "Semprotan Serangga",
}

@onready var _coins_label: Label = %CoinsLabel
@onready var _score_label: Label = %ScoreLabel
@onready var _dmg_label: Label = %DmgLabel
@onready var _cooldown_label: Label = %CooldownLabel
@onready var _elapsed_label: Label = %ElapsedLabel
@onready var _mode_label: Label = %ModeLabel
@onready var _anti_soft_lock_banner: PanelContainer = %AntiSoftLockBanner

@onready var _reel_colors: Array[ColorRect] = [%Reel0Color, %Reel1Color, %Reel2Color]
@onready var _reel_labels: Array[Label] = [%Reel0Label, %Reel1Label, %Reel2Label]
@onready var _roll_button: Button = %RollButton
@onready var _outcome_label: Label = %OutcomeLabel
@onready var _active_effect_label: Label = %ActiveEffectLabel
@onready var _roll_stats_label: Label = %RollStatsLabel
@onready var _markov_label: Label = %MarkovLabel
@onready var _spawn_info_label: Label = %SpawnInfoLabel

@onready var _dmg_upgrade_button: Button = %DmgUpgradeButton
@onready var _cooldown_upgrade_button: Button = %CooldownUpgradeButton
@onready var _luck_upgrade_button: Button = %LuckUpgradeButton

@onready var _hand_button: Button = %HandButton
@onready var _swatter_button: Button = %SwatterButton
@onready var _spray_button: Button = %SprayButton

@onready var _fruit_counts_label: Label = %FruitCountsLabel
@onready var _fly_kills_label: Label = %FlyKillsLabel
@onready var _feedback_label: Label = %FeedbackLabel

var _owned_tools: Dictionary = {
	"hand": true,
	"swatter": false,
	"spray": false,
}


func _ready() -> void:
	_roll_button.pressed.connect(func() -> void: roll_requested.emit())
	_dmg_upgrade_button.pressed.connect(func() -> void: buy_upgrade_requested.emit("Dmg"))
	_cooldown_upgrade_button.pressed.connect(func() -> void: buy_upgrade_requested.emit("Cooldown"))
	_luck_upgrade_button.pressed.connect(func() -> void: buy_upgrade_requested.emit("Luck"))
	_hand_button.pressed.connect(_on_tool_button_pressed.bind("Hand", "hand"))
	_swatter_button.pressed.connect(_on_tool_button_pressed.bind("Swatter", "swatter"))
	_spray_button.pressed.connect(_on_tool_button_pressed.bind("Spray", "spray"))


## Menerima string JSON hasil SlotEconomy::build_panel_view_json() dari GameBridge.
func apply_panel_view_json(json_text: String) -> void:
	var parsed: Variant = JSON.parse_string(json_text)
	if parsed is Dictionary:
		apply_panel_view(parsed)
	else:
		show_feedback("Gagal membaca data panel slot (JSON tidak valid).", true)


## Memperbarui seluruh tampilan panel kanan dari Dictionary SlotPanelView.
func apply_panel_view(data: Dictionary) -> void:
	var coins := int(data.get("coins", 0))
	var score := int(data.get("score", 0))
	var dmg := int(data.get("dmg", 1))
	var click_cooldown := float(data.get("click_cooldown", 0.35))
	var elapsed_secs := float(data.get("elapsed_secs", 0.0))
	var milestone_reached := bool(data.get("milestone_reached", false))
	var endless_mode := bool(data.get("endless_mode", false))
	var anti_soft_lock_active := bool(data.get("anti_soft_lock_active", false))

	_coins_label.text = "Koin: %d" % coins
	_score_label.text = "Skor: %d" % score
	_dmg_label.text = "DMG: %d" % dmg
	_cooldown_label.text = "Cooldown: %.2f dtk" % click_cooldown
	_elapsed_label.text = "Waktu: %.1f dtk" % elapsed_secs
	_mode_label.text = _format_mode_text(milestone_reached, endless_mode)
	_anti_soft_lock_banner.visible = anti_soft_lock_active

	var reels_variant: Variant = data.get("reels", ["Banana", "Banana", "Banana"])
	if reels_variant is Array:
		for i in range(3):
			var fruit_key := str(reels_variant[i]) if i < reels_variant.size() else "Banana"
			_reel_colors[i].color = FRUIT_COLORS.get(fruit_key, Color(0.75, 0.72, 0.68, 1.0))
			_reel_labels[i].text = str(FRUIT_LABELS.get(fruit_key, fruit_key))

	var roll_locked := bool(data.get("roll_locked", false))
	_roll_button.disabled = roll_locked or anti_soft_lock_active
	if roll_locked:
		_roll_button.text = "Slot Aktif (Terkunci)"
	elif anti_soft_lock_active:
		_roll_button.text = "Koin Belum Cukup"
	else:
		_roll_button.text = "Putar Slot"

	var last_outcome_var: Variant = data.get("last_outcome", null)
	var outcome_text := "Belum diputar"
	if last_outcome_var is String:
		outcome_text = str(OUTCOME_LABELS.get(last_outcome_var, last_outcome_var))
	_outcome_label.text = "Hasil terakhir: %s" % outcome_text

	var active_fruit_var: Variant = data.get("active_fruit", null)
	var active_fruit_text := "-"
	if active_fruit_var is String:
		active_fruit_text = str(FRUIT_LABELS.get(active_fruit_var, active_fruit_var))
	var has_power_effect := bool(data.get("has_power_effect", false))
	var is_mutation := bool(data.get("is_mutation", false))
	var drop_multiplier := int(data.get("drop_multiplier", 1))
	var timer_left := float(data.get("timer_left", 0.0))
	var effect_tag := ""
	if is_mutation:
		effect_tag = " [Mutasi]"
	elif has_power_effect:
		effect_tag = " [Power]"
	_active_effect_label.text = "Buah aktif: %s%s | Bonus: %dx | Timer: %.1f dtk" % [
		active_fruit_text, effect_tag, drop_multiplier, timer_left
	]

	var roll_count := int(data.get("roll_count", 0))
	var pity_counter := int(data.get("pity_counter", 0))
	var last_state_key := str(data.get("last_state_fruit", "Banana"))
	var last_state_text := str(FRUIT_LABELS.get(last_state_key, last_state_key))
	_roll_stats_label.text = "Total roll: %d | Pity: %d | State: %s" % [
		roll_count, pity_counter, last_state_text
	]

	var probs_var: Variant = data.get("stationary_probs", [0.5, 0.4, 0.1])
	var p_banana := 0.0
	var p_mango := 0.0
	var p_watermelon := 0.0
	if probs_var is Array and probs_var.size() >= 3:
		p_banana = float(probs_var[0]) * 100.0
		p_mango = float(probs_var[1]) * 100.0
		p_watermelon = float(probs_var[2]) * 100.0
	_markov_label.text = "Peluang Markov: Pisang %.1f%% | Mangga %.1f%% | Semangka %.1f%%" % [
		p_banana, p_mango, p_watermelon
	]

	var spawn_cap := int(data.get("spawn_cap", 0))
	var spawn_rate_sec := float(data.get("spawn_rate_sec", 0.0))
	_spawn_info_label.text = "Spawn maks: %d lalat | Jeda: %.1f dtk" % [spawn_cap, spawn_rate_sec]

	var upgrades: Dictionary = _as_dict(data.get("upgrades", {}))
	var next_costs: Dictionary = _as_dict(data.get("next_costs", {}))
	_update_upgrade_button(
		_dmg_upgrade_button, "DMG", int(upgrades.get("dmg_level", 1)),
		int(next_costs.get("dmg_cost", 0)), coins
	)
	_update_upgrade_button(
		_cooldown_upgrade_button, "Cooldown", int(upgrades.get("cooldown_level", 1)),
		int(next_costs.get("cooldown_cost", 0)), coins
	)
	_update_upgrade_button(
		_luck_upgrade_button, "Keberuntungan Slot", int(upgrades.get("luck_level", 1)),
		int(next_costs.get("luck_cost", 0)), coins
	)

	var owned: Dictionary = _as_dict(data.get("owned_tools", {}))
	_owned_tools = {
		"hand": bool(owned.get("hand", true)),
		"swatter": bool(owned.get("swatter", false)),
		"spray": bool(owned.get("spray", false)),
	}
	var active_tool := str(data.get("active_tool", "Hand"))
	_update_tool_button(_hand_button, "Hand", bool(_owned_tools["hand"]), active_tool, 0, coins)
	_update_tool_button(
		_swatter_button, "Swatter", bool(_owned_tools["swatter"]), active_tool,
		int(next_costs.get("swatter_cost", 0)), coins
	)
	_update_tool_button(
		_spray_button, "Spray", bool(_owned_tools["spray"]), active_tool,
		int(next_costs.get("spray_cost", 0)), coins
	)

	var fruit_counts: Dictionary = _as_dict(data.get("fruit_counts", {}))
	_fruit_counts_label.text = "Buah: Pisang %d | Mangga %d | Semangka %d" % [
		int(fruit_counts.get("banana", 0)),
		int(fruit_counts.get("mango", 0)),
		int(fruit_counts.get("watermelon", 0)),
	]

	var fly_kills: Dictionary = _as_dict(data.get("fly_kills", {}))
	_fly_kills_label.text = "Lalat: Hitam %d | Buah %d | Mutant %d" % [
		int(fly_kills.get("black", 0)),
		int(fly_kills.get("fruit", 0)),
		int(fly_kills.get("mutant", 0)),
	]


## Menampilkan pesan status atau error hasil respons dari Rust di bagian bawah panel.
func show_feedback(message: String, is_error: bool = false) -> void:
	_feedback_label.text = message
	var color := Color(1.0, 0.56, 0.52, 1.0) if is_error else Color(0.77, 0.91, 0.56, 1.0)
	_feedback_label.add_theme_color_override("font_color", color)


func _on_tool_button_pressed(tool_kind: String, owned_key: String) -> void:
	if bool(_owned_tools.get(owned_key, false)):
		select_tool_requested.emit(tool_kind)
	else:
		buy_tool_requested.emit(tool_kind)


func _update_upgrade_button(
	button: Button, title: String, level: int, cost: int, coins: int
) -> void:
	button.text = "%s Lv.%d - Beli (%d koin)" % [title, level, cost]
	button.disabled = coins < cost


func _update_tool_button(
	button: Button, tool_kind: String, owned: bool, active_tool: String, cost: int, coins: int
) -> void:
	var label := str(TOOL_LABELS.get(tool_kind, tool_kind))
	if owned:
		if active_tool == tool_kind:
			button.text = "%s (Dipakai)" % label
			button.disabled = true
		else:
			button.text = "%s (Pakai)" % label
			button.disabled = false
	else:
		button.text = "%s - Beli (%d koin)" % [label, cost]
		button.disabled = coins < cost


func _format_mode_text(milestone_reached: bool, endless_mode: bool) -> String:
	if milestone_reached:
		return "Mode: Lulus (Endless)"
	if endless_mode:
		return "Mode: Endless"
	return "Mode: Ronde Utama"


func _as_dict(value: Variant) -> Dictionary:
	return value if value is Dictionary else {}
