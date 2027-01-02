//! The core: rules authority and timing (docs/engine-design.md, "Layers: core, shared mechanics, cards").
//!
//! The engine is a step function. [`Game::run`] works the agenda until a frame asks something or the game ends;
//! [`Game::answer`] gives the answer and runs on. Between the two, the game is plain data: copy it with `clone`.

pub mod tree;
mod actions;
mod activate;
mod advice;
mod cast;
mod lands;
mod mana;
mod pay;
mod permissions;
mod special;
mod target_demands;
mod targets;
mod x_rules;
#[cfg(test)]
mod on_threads;
#[cfg(test)]
mod computed_x_tests;
#[cfg(test)]
mod cant_have_tests;
#[cfg(test)]
mod triggered_cause_bans_tests;
#[cfg(test)]
mod loyalty_cost_tests;
#[cfg(test)]
mod loyalty_twice_tests;
#[cfg(test)]
mod ability_acquisition_identity_tests;
#[cfg(test)]
mod expend_tests;
#[cfg(test)]
mod forage_tests;
#[cfg(test)]
mod linked_created_tokens_tests;
#[cfg(test)]
mod delayed_capture_tests;
#[cfg(test)]
mod rebound_hand_tests;
mod takeback;
mod required;
mod restart;
#[cfg(test)]
mod restart_tests;
mod speculate;
#[cfg(test)]
mod speculate_tests;
#[cfg(test)]
mod base_power_tests;
#[cfg(test)]
mod takeback_tests;
#[cfg(test)]
mod mana_rider_tests;
#[cfg(test)]
mod mana_source_tests;
#[cfg(test)]
mod repeated_option_tests;
#[cfg(test)]
mod legendary_mana_tests;
#[cfg(test)]
mod colorless_eldrazi_mana_tests;
#[cfg(test)]
mod colorless_spells_mana_tests;
#[cfg(test)]
mod as_transforms_tests;
#[cfg(test)]
mod as_attached_tests;
#[cfg(test)]
mod daybound_copy_tests;
#[cfg(test)]
mod dilemma_tests;
#[cfg(test)]
mod first_draw_reveal_tests;
#[cfg(test)]
mod token_faces_tests;
#[cfg(test)]
mod flip_tests;
#[cfg(test)]
mod copied_subtypes_tests;
#[cfg(test)]
mod text_box_tests;
#[cfg(test)]
mod intrinsic_counters_tests;
#[cfg(test)]
mod attack_effect_tests;
#[cfg(test)]
mod attack_tap_rule_tests;
#[cfg(test)]
mod attack_limit_tests;
#[cfg(test)]
mod attack_restriction_tests;
#[cfg(test)]
mod lasting_attack_tests;
#[cfg(test)]
mod attack_option_tests;
#[cfg(test)]
mod exert_tests;
#[cfg(test)]
mod history_event_kind_tests;
#[cfg(test)]
mod untap_together_tests;
#[cfg(test)]
mod tap_by_tests;
#[cfg(test)]
mod attacking_tokens_tests;
mod attach;
mod attractions;
#[cfg(test)]
mod attractions_tests;
#[cfg(test)]
mod aura_identity_tests;
mod counters;
#[cfg(test)]
mod effect_scope_tests;
#[cfg(test)]
mod combat_assignment_tests;
mod day_night;
mod designations;
mod pairing;
#[cfg(test)]
mod pairing_tests;
#[cfg(test)]
mod soulbond_tests;
mod layers;
mod timestamp_order;
mod library_visibility;
#[cfg(test)]
mod library_visibility_tests;
#[cfg(test)]
mod mana_under_way_tests;
#[cfg(test)]
mod covered_window_tests;
#[cfg(test)]
mod graveyard_mana_tests;
mod hand_visibility;
#[cfg(test)]
mod hand_visibility_tests;
#[cfg(test)]
mod forecast_tests;
mod world;
mod given;
mod loops;
mod merge;
#[cfg(test)]
mod merge_tests;
#[cfg(test)]
mod read_ahead_tests;
#[cfg(test)]
mod resolved_trigger_tests;
mod ops;
mod combat_changes;
#[cfg(test)]
mod combat_changes_tests;
mod phasing;
#[cfg(test)]
mod any_color_spell_tests;
#[cfg(test)]
mod spend_any_mana_timing_tests;
#[cfg(test)]
mod spend_any_mana_ability_tests;
#[cfg(test)]
mod spend_as_though_tests;
#[cfg(test)]
mod colorless_mana_tests;
#[cfg(test)]
mod back_face_targets_tests;
#[cfg(test)]
mod cast_as_spell_tests;
#[cfg(test)]
mod cast_permission_tests;
#[cfg(test)]
mod cloak_tests;
#[cfg(test)]
mod coin_flip_rules_tests;
#[cfg(test)]
mod dice_rules_tests;
#[cfg(test)]
mod permission_caption_tests;
#[cfg(test)]
mod sideboard_tests;
#[cfg(test)]
mod exile_way_tests;
#[cfg(test)]
mod morph_tests;
#[cfg(test)]
mod new_timestamp_tests;
#[cfg(test)]
mod timestamp_order_tests;
#[cfg(test)]
mod face_down_reveal_tests;
#[cfg(test)]
mod prototype_tests;
#[cfg(test)]
mod fused_halves_tests;
#[cfg(test)]
mod paid_alternative_tests;
#[cfg(test)]
mod permission_instance_tests;
#[cfg(test)]
mod phyrexian_life_tests;
#[cfg(test)]
mod symbol_life_tests;
#[cfg(test)]
mod compleated_tests;
#[cfg(test)]
mod hybrid_phyrexian_tests;
#[cfg(test)]
mod hybrid_kicker_tests;
#[cfg(test)]
mod splice_tests;
#[cfg(test)]
mod spell_gains_tests;
#[cfg(test)]
mod spell_replacement_tests;
#[cfg(test)]
mod assist_tests;
#[cfg(test)]
mod extra_turn_history_tests;
#[cfg(test)]
mod turn_skip_tests;
#[cfg(test)]
mod combat_skip_tests;
#[cfg(test)]
mod additional_phase_tests;
#[cfg(test)]
mod surge_freerunning_tests;
#[cfg(test)]
mod awaken_tests;
#[cfg(test)]
mod way_targets_tests;
#[cfg(test)]
mod control_at_once_tests;
#[cfg(test)]
mod control_ban_tests;
#[cfg(test)]
mod monarch_tests;
#[cfg(test)]
mod ascend_tests;
#[cfg(test)]
mod lose_protection_and_ward_tests;
#[cfg(test)]
mod rule_sources_tests;
#[cfg(test)]
mod can_gain_life_tests;
#[cfg(test)]
mod life_together_tests;
#[cfg(test)]
mod skip_next_tests;
#[cfg(test)]
mod damage_life_results_tests;
#[cfg(test)]
mod return_at_once_tests;
#[cfg(test)]
mod linked_text_tests;
#[cfg(test)]
mod loser_check_tests;
#[cfg(test)]
mod history_cut_tests;
#[cfg(test)]
mod name_kind_tests;
#[cfg(test)]
mod inherent_trigger_tests;
#[cfg(test)]
mod dungeon_tests;
#[cfg(test)]
mod copy_card_tests;
#[cfg(test)]
mod copy_spell_tests;
#[cfg(test)]
mod cost_parts_tests;
#[cfg(test)]
mod pay_times_tests;
#[cfg(test)]
mod resolution_x_bound_tests;
#[cfg(test)]
mod protection_qualities_tests;
#[cfg(test)]
mod aura_sparing_protection_tests;
#[cfg(test)]
mod bestowed_tests;
#[cfg(test)]
mod no_other_auras_tests;
#[cfg(test)]
mod no_new_auras_tests;
#[cfg(test)]
mod hexproof_ignored_for_you_tests;
#[cfg(test)]
mod lasting_targeting_tests;
#[cfg(test)]
mod targeter_tests;
#[cfg(test)]
mod mode_counts_tests;
#[cfg(test)]
mod choose_x_modes_tests;
#[cfg(test)]
mod opponent_modes_tests;
#[cfg(test)]
mod pawprint_tests;
#[cfg(test)]
mod pay_to_end_tests;
#[cfg(test)]
mod special_action_cost_tests;
#[cfg(test)]
mod slot_targets_cost_tests;
#[cfg(test)]
mod each_opponent_target_tests;
#[cfg(test)]
mod divided_activation_tests;
#[cfg(test)]
mod random_target_tests;
#[cfg(test)]
mod waterbend_x_tests;
#[cfg(test)]
mod x_and_kicks_tests;
#[cfg(test)]
mod x_mana_tests;
#[cfg(test)]
mod x_paid_tests;
#[cfg(test)]
mod x_minimum_tests;
#[cfg(test)]
mod flash_x_tests;
#[cfg(test)]
mod given_keyword_cost_tests;
#[cfg(test)]
mod exile_activation_tests;
#[cfg(test)]
mod cost_choice_tests;
#[cfg(test)]
mod triggered_mana_tests;
#[cfg(test)]
mod x_defined_tests;
#[cfg(test)]
mod waterbend_cost_tests;
#[cfg(test)]
mod together_targets_tests;
#[cfg(test)]
mod target_check_tests;
#[cfg(test)]
mod stale_move_tests;
#[cfg(test)]
mod graveyard_cards_tests;
#[cfg(test)]
mod library_cards_tests;
#[cfg(test)]
mod left_token_tests;
#[cfg(test)]
mod suspend_haste_tests;
#[cfg(test)]
mod suspend_last_counter_tests;
#[cfg(test)]
mod entering_judged_tests;
#[cfg(test)]
mod entering_moves_tests;
#[cfg(test)]
mod entered_known_tests;
#[cfg(test)]
mod enters_attacking_tests;
#[cfg(test)]
mod destroy_selection_tests;
#[cfg(test)]
mod enter_rules_tests;
#[cfg(test)]
mod permanent_enter_rules_tests;
#[cfg(test)]
mod enter_as_copy_rules_tests;
#[cfg(test)]
mod together_damage_tests;
#[cfg(test)]
mod together_destroy_tests;
#[cfg(test)]
mod land_play_rules_tests;
#[cfg(test)]
mod given_additional_trigger_tests;
#[cfg(test)]
mod ability_triggered_tests;
#[cfg(test)]
mod given_play_rule_tests;
#[cfg(test)]
mod given_cost_change_tests;
#[cfg(test)]
mod given_replacement_tests;
#[cfg(test)]
mod given_way_tests;
#[cfg(test)]
mod exiled_with_permission_tests;
#[cfg(test)]
mod noted_mana_value_tests;
#[cfg(test)]
mod emblem_maker_tests;
#[cfg(test)]
mod secret_choice_tests;
#[cfg(test)]
mod choice_publication_tests;
#[cfg(test)]
mod instant_sorcery_entering_tests;
#[cfg(test)]
mod flashback_cost_tests;
#[cfg(test)]
mod kicked_mana_tests;
#[cfg(test)]
mod instructing_tests;
#[cfg(test)]
mod search_once_tests;
#[cfg(test)]
mod attached_entry_tests;
#[cfg(test)]
mod enters_as_tests;
#[cfg(test)]
mod left_battlefield_tests;
#[cfg(test)]
mod land_text_tests;
#[cfg(test)]
mod leave_game_tests;
#[cfg(test)]
mod departed_player_verbs_tests;
#[cfg(test)]
mod concession_tests;
#[cfg(test)]
mod concession_between_questions_tests;
#[cfg(test)]
mod count_width_tests;
#[cfg(test)]
mod left_player_choice_tests;
#[cfg(test)]
mod departed_information_tests;
#[cfg(test)]
mod look_back_tests;
#[cfg(test)]
mod functioning_zone_tests;
#[cfg(test)]
mod mixed_zone_tests;
#[cfg(test)]
mod mana_added_tests;
#[cfg(test)]
mod mana_trigger_tests;
#[cfg(test)]
mod mana_counter_cost_tests;
#[cfg(test)]
mod next_turn_delayed_tests;
#[cfg(test)]
mod watching_until_next_turn_tests;
#[cfg(test)]
mod blocking_status_tests;
#[cfg(test)]
mod end_combat_phase_tests;
#[cfg(test)]
mod own_text_tests;
#[cfg(test)]
mod given_words_tests;
#[cfg(test)]
mod state_trigger_instance_tests;
#[cfg(test)]
mod granting_identity_tests;
#[cfg(test)]
mod given_text_tests;
#[cfg(test)]
mod token_plus_tests;
#[cfg(test)]
mod token_capacity_tests;
#[cfg(test)]
mod draw_doubler_tests;
#[cfg(test)]
mod proliferate_doubler_tests;
#[cfg(test)]
mod instead_effects_tests;
#[cfg(test)]
mod effect_text_tests;
#[cfg(test)]
mod resolved_damage_rule_tests;
#[cfg(test)]
mod spells_cant_be_countered_tests;
#[cfg(test)]
mod ward_words_tests;
#[cfg(test)]
mod still_resolves_tests;
#[cfg(test)]
mod trigger_targets_ahead_tests;
#[cfg(test)]
mod hexproof_from_abilities_tests;
#[cfg(test)]
mod player_hexproof_from_tests;
#[cfg(test)]
mod player_shroud_tests;
#[cfg(test)]
mod player_protection_tests;
#[cfg(test)]
mod mana_cost_change_tests;
#[cfg(test)]
mod mana_replacement_tests;
#[cfg(test)]
mod tap_cost_mana_tests;
#[cfg(test)]
mod repeated_mana_tests;

#[cfg(test)]
mod mana_producible_tests;
#[cfg(test)]
mod replacement_instruction_tests;
#[cfg(test)]
mod unsuspect_tests;
#[cfg(test)]
mod cant_become_suspected_tests;
#[cfg(test)]
mod cant_transform_tests;
#[cfg(test)]
mod renown_tests;
#[cfg(test)]
mod colorless_damage_source_tests;
#[cfg(test)]
mod damage_expansion_tests;
#[cfg(test)]
mod entry_order_tests;
#[cfg(test)]
mod excess_damage_tests;
#[cfg(test)]
mod must_block_tests;
#[cfg(test)]
mod multi_block_tests;

#[cfg(test)]
mod blocked_transition_tests;
#[cfg(test)]
mod the_ring_tests;
#[cfg(test)]
mod room_door_tests;
#[cfg(test)]
mod play_permission_tests;
#[cfg(test)]
mod preparation_tests;
#[cfg(test)]
mod convoked_tests;
#[cfg(test)]
mod delve_link_tests;
#[cfg(test)]
mod crewed_tests;
#[cfg(test)]
mod cycled_tests;
#[cfg(test)]
mod any_player_action_tests;
#[cfg(test)]
mod control_look_back_tests;
#[cfg(test)]
mod hideaway_look_tests;
#[cfg(test)]
mod bent_event_tests;
#[cfg(test)]
mod connive_event_tests;
#[cfg(test)]
mod day_night_event_tests;
#[cfg(test)]
mod discover_event_tests;
#[cfg(test)]
mod investigate_event_tests;
#[cfg(test)]
mod clash_tests;
#[cfg(test)]
mod villainous_tests;
#[cfg(test)]
mod vote_tests;
#[cfg(test)]
mod kinship_tests;
#[cfg(test)]
mod explore_event_tests;
#[cfg(test)]
mod counters_putter_tests;
#[cfg(test)]
mod entering_counters_putter_tests;
#[cfg(test)]
mod counters_together_tests;
#[cfg(test)]
mod player_counters_put_tests;
#[cfg(test)]
mod pt_counter_tests;
#[cfg(test)]
mod toxic_tests;
#[cfg(test)]
mod remove_up_to_tests;
#[cfg(test)]
mod counter_removal_ban_tests;
#[cfg(test)]
mod counters_removed_tests;
#[cfg(test)]
mod room_copy_tests;
#[cfg(test)]
mod uncopied_color_tests;
#[cfg(test)]
mod many_static_sources_tests;
mod replace;
mod resolve;
#[cfg(test)]
mod sacrifice_controller_tests;
mod searching;
#[cfg(test)]
mod short_choice_tests;
mod settle;
mod speed;
mod static_rules;
#[cfg(test)]
mod static_rule_source_tests;
#[cfg(test)]
mod transformed_cast_tests;
#[cfg(test)]
mod cast_only_if_tests;
mod turn;
mod untap_limits;
#[cfg(test)]
mod cant_become_untapped_tests;
#[cfg(test)]
mod untap_interval_tests;
#[cfg(test)]
mod combat_lki_tests;
#[cfg(test)]
mod entry_actor_tests;
#[cfg(test)]
mod resolving_counter_cost_tests;
#[cfg(test)]
mod cumulative_mana_tests;
#[cfg(test)]
mod counter_ceiling_tests;
#[cfg(test)]
mod identical_replacement_tests;
#[cfg(test)]
mod each_counter_tests;
#[cfg(test)]
mod counter_maximum_tests;
#[cfg(test)]
mod counters_remain_tests;
#[cfg(test)]
mod wide_number_tests;
#[cfg(test)]
mod regeneration_ban_tests;
#[cfg(test)]
mod lasting_rules_tests;
#[cfg(test)]
mod lasting_card_rules_tests;
#[cfg(test)]
mod untap_bans_tests;
#[cfg(test)]
mod untap_others_tests;
#[cfg(test)]
mod commander_tests;
#[cfg(test)]
mod command_zone_tests;
#[cfg(test)]
mod command_zone_cost_tests;
#[cfg(test)]
mod stack_cost_tests;
#[cfg(test)]
mod way_cost_change_tests;
mod validate;

use cantrip_api::*;
use cantrip_state::{Frame, FrameKind, Mark, Rng, SecretChoice};

pub use advice::{activation_alternative, activation_costs, cast_face_of, cast_total, describe, lasting_way_text, granted_cast_cost, life_for_cast, option_costs, OptionCosts, Advice, looks_payable, looks_payable_with_mana_to_spare, advice_copies, sacrifices_for_reduction, most_affordable_x, replaced_mana_yields, worked_out_mana_yields, options_with_mana_to_spare, payment_mana_options_with_mana_to_spare, spend_as_though_now};
pub use permissions::{exile_cast_texts, permission_taken};
pub use special::{mana_special_action, own_special_actions, own_special_action_cost, OwnSpecialAction, revealed_companion, special_action_costs};
pub use validate::{as_asked, check as check_answer, default_name, distribution_problem, name_problem, nameable, selection_verdict, target_verdict, first_obliged_answer, first_choices, attack_targets};
pub use turn::{eligible_companions, REVEAL_COMPANION};
pub use layers::{ApplyContract, apply_contract_check, chars, control_order, live, summoning_sick};

/// The text a run reads where it is not the resolving ability's (`Game::effect_words`): its source, its words, and the number
/// and the player a lasting effect's words fixed as it was made (0 and `None` for any other text).
pub(crate) type EffectText = (ObjectId, Words, u32, Option<PlayerId>);

/// One game: the state, what has happened, and the card table it is played with.
pub struct Game {
    pub state: GameState,
    /// The event history (`cantrip_api::history`): every event since the game began, in order, with its serial,
    /// turn, step and cause. Cut back only with the journal, when a run is redone. A game that was restarted (CR 728) is another
    /// game, whose history begins there: this is all the rules and the cards ever read, so no question of the past reaches further.
    pub log: Vec<Record>,
    /// The events of the games that ended as this one was restarted, end to end, each game's serials its own: what the game-log tree
    /// and those who watch a game (the host, a seat's knowledge) go through on their way here, and no rule reads. As many as
    /// `GameState::began` says. Empty, and nothing allocated, in a game that never was restarted.
    pub past: Vec<Record>,
    /// The game log as the search tree, and the node the working state is at (`tree`).
    pub tree: tree::Tree,
    pub at: tree::NodeId,
    pub cards: &'static CardTable,
    /// Check that every rollback restores the state exactly, and that going up the game tree and back down makes the
    /// journal again as it was written (slow; for tests). See [`Game::verifying`].
    pub verify: bool,
    /// The most events the game records: one that reaches it is a draw (`MAX_GAME_EVENTS`). Smaller in a test.
    pub max_events: usize,
    /// While the triggers of an event are looked for, where the history ends for the triggers' own questions: before the
    /// event, which is already recorded so that the continuous effects that read the history see it (CR 603.10). None
    /// otherwise.
    pub(crate) history_end: Option<usize>,
    /// Where the state triggers stand in the run of a resolution (`StateCheck`). Bookkeeping of a call, not of the game.
    pub(crate) check: StateCheck,
    /// What the offer of the actions a player may take asks of the spells cards would be (`cast::as_cast::SpellsAsCast`), while
    /// `actions::priority_options` answers. Bookkeeping of a call, not of the game.
    pub(crate) spells_as_cast: std::cell::RefCell<cast::as_cast::SpellsAsCast>,
    /// One ability's own text is being read: the one taken up (`Cx::ability_text`, `Cx::as_ability`, with its words in
    /// `effect_words`), or else the resolving one (`Cx::own_text`) - its condition, its targets and its instructions, where
    /// `Query::words` of its source answers the words the ability was put on the stack with (`StackItem::words`, CR
    /// 113.7a). Off while the engine asks other abilities - triggers, replacement effects, state triggers, durations, every
    /// static ability (`Query::others_text`) - in the middle of them: those are their own text, the source's now.
    /// Bookkeeping of a call, not of the game.
    pub(crate) own_text: std::cell::Cell<bool>,
    /// The text being read where it is not the resolving ability's: its source, its words, and the number and the player a
    /// resolved replacement or prevention effect fixed as it was made (`EffectKind::Replacement`'s `value`,
    /// `Query::replacement_value`; `EffectKind::ReplacementRule`'s `player`, `Query::replacement_player`), whose follow-up instructions are running; or an ability taken up from its source
    /// (`Cx::ability_text`) - offered, announced, paid for, resolving without the stack - in the words of the text that gave
    /// it. Bookkeeping of a call only; other abilities asked during it read their own text, as with a resolving stack ability.
    pub(crate) effect_words: std::cell::Cell<Option<EffectText>>,
    /// The event under way - the innermost, where one is made in the middle of another - with what its replacement and
    /// prevention effects have left to do once it has happened (`replace::event`, CR 121.7, 615.5). Bookkeeping of a call, not
    /// of the game.
    pub(crate) afterward: Option<replace::UnderWay>,
    /// While permanents that enter together are worked out: what their devour abilities sacrifice so far, all of it sacrificed at the
    /// same time once each has chosen (`ops::devours_together`; Mycoloth's ruling, 2008-10-01). Bookkeeping of a call, not of the game.
    pub(crate) devouring: Option<Vec<ObjectId>>,
    /// Which lasting "the next time ... enter as copies" effects (`EffectKind::NextEnterAsCopies`, by timestamp) have applied to an
    /// object whose entry is worked out: they are used up once it arrives (`ops::next_copies_used`), so that they apply to all
    /// that enter with it, and are not where it doesn't enter after all. Bookkeeping of a call, not of the game.
    pub(crate) next_copies: Vec<(ObjectId, u32)>,
    /// The text boxes chosen to be exchanged as an object enters whose entry is worked out: that object, the creature chosen, and
    /// the text box that creature gets (`EffectKind::HoldText`), once the object arrives (`ops::texts_exchanged`). Bookkeeping of a call, as
    /// `next_copies` is.
    pub(crate) next_texts: Vec<(ObjectId, ObjectId, u32)>,
    /// The current mana activation's X, scoped across nested activations and reset before suspension returns.
    pub(crate) mana_activation_x: Option<u32>,
    /// The "when that mana is spent" delayed ability the mana ability being activated gives the mana it produces
    /// (`ManaFrom::rider`, `Adds::when_spent`), 0 for none. Bookkeeping of that activation, scoped with it.
    pub(crate) mana_rider: u32,
    /// The current immediate mana ability's history anchors (CR 605.3, 611.2b), scoped with its activation X.
    /// Bookkeeping of this call, never per-card remembered state; nested abilities restore the enclosing interval.
    mana_interval: Option<ManaInterval>,
    /// The activated ability being activated now (CR 602.2), from its announcement to the end of paying its costs, the mana
    /// abilities that pay them included (`Query::activation_under_way`). Bookkeeping of this call, never per-card state;
    /// restored as the activation ends, however it ends.
    pub(crate) activation: Option<cantrip_api::ActivationUnderWay>,
    /// The creatures chosen to attack while they are being declared as attackers (CR 508.1a-k), from the choice until they
    /// become attacking creatures or the declaration is taken back (`Query::is_being_declared_as_attacker`). Bookkeeping of
    /// this call, never per-card state: a run that asks a question in between declares them again.
    pub(crate) declaring: Vec<ObjectId>,
    /// The permanent dependencies currently being read for CR 106.7. Bookkeeping of a query, not game state:
    /// a dependency with no independently defined output supplies no type (CR 106.5).
    pub(crate) producible_path: std::cell::RefCell<Vec<ObjectId>>,
    /// Chance outcomes tried by a CR 106.7 advice run, independent of the real game's random generator.
    pub(crate) hypothetical_chance: Option<mana::yields::HypotheticalChance>,
    /// What the run under way has done with mana abilities, for taking an action back without reversing the ones that may
    /// not be (`takeback`, CR 734.1). Bookkeeping of a run, not of the game.
    pub(crate) takeback: takeback::Takeback,
    /// The continuous effect the instruction under way is making (`Cx::instruction`, CR 611.2a, 613.6): `Some` while an
    /// instruction is open, holding the timestamp of the effect once its first change of a layer has begun (CR 613.7b);
    /// every other change of a layer the instruction makes takes it too, whatever object it names as its source (a loop
    /// over objects that are each their own source), and the layers make one effect of the changes from one source on one
    /// object (`layers::collect_entries`). A sentence's end (`end_sentence`), a replacement's own instructions and a mana
    /// ability activated or resolving within the instruction (`Cx::with_mana_interval`) begin another. None outside an
    /// instruction. Bookkeeping of a call.
    pub(crate) effect_scope: Option<Option<u32>>,
    /// When the choices asked now are told to every player (`Event::Chose`): those of several players asked in turn by one
    /// instruction before what they chose is done together (CR 101.4, 101.4b), and what is kept of them till then. `Some` only
    /// inside `Game::choosing_in_turn`, which restores it as it returns, and cleared as each frame begins. Bookkeeping of a call.
    pub(crate) choices_announced: Option<Telling>,
    /// Whether what is asked now is asked for things that happen at one time, outside `Cx::one_event` (`Cx::at_once`).
    /// Bookkeeping of a call, cleared as each frame begins.
    pub(crate) at_once: bool,
    /// The choices made so far for the event being worked out (`Cx::one_event`, `Cx::at_once`), as the records they become
    /// (`Event::Chose`) once another player is about to choose for it (CR 101.4b, `Cx::tell_waiting`): no one is told what one
    /// player alone is asked. Empty, and nothing allocated, where nothing is asked. Bookkeeping of a run.
    pub(crate) choices_waiting: Vec<Event>,
    /// The spell being cast (`cast::cast`), from when it is put on the stack until it has become cast (CR 601.2a-i): the cast
    /// goes no further once its caster or the spell leaves the game (`Cx::still_casting`). Cleared as each frame
    /// begins. Bookkeeping of a call.
    pub(crate) casting: Option<Casting>,
    /// The cost changes the cast of a spell makes itself (CR 601.2f), each effect's its own: what the permission it is cast by
    /// does (`CastTerms::reduced`, `cost_change`), what each optional additional cost its caster pays does to it (`CostOption::change`: the
    /// Defilers), and what the parts of its cost take off in mana of each type once what they take is chosen
    /// (`PayRule::less_mana`: offering, CR 702.48a). Of the spell being cast, or of the card the advice judges as cast so
    /// (`cast::cost::cast_change`). Each is one of the spell's cost changes from then on (`deltas_each`), so whatever works out a
    /// total has it. Cleared as a cast begins. Bookkeeping of a call; empty, and nothing allocated, in nearly every cast.
    pub(crate) cast_changes: std::cell::RefCell<Vec<(ObjectId, cast::cost::CastDelta)>>,
    /// Which keyword's cost the spell being cast is cast for (CR 118.9, `CastFor`), from when it is put on the stack, or the card the
    /// advice judges as cast so (`cast::cost::judged_for`). Cleared as each frame begins. Bookkeeping of a call.
    pub(crate) cast_for: std::cell::Cell<Option<CastFor>>,
    /// While `Cx::ask_anew` asks: whether a player has left the game at the question. None while nothing is asked so.
    /// Bookkeeping of a call.
    pub(crate) asking_anew: Option<bool>,
    /// The event being worked out whole before any of it happens (`Cx::one_event`). Bookkeeping of a run, cleared as each
    /// frame begins.
    pub(crate) one_event: OneEvent,
}

/// How what `Game::choosing_in_turn` asks is told, and what it has yet to tell.
#[derive(Clone, Debug)]
pub(crate) struct Telling {
    told: ChoicesTold,
    /// The records of the choices made so far, for `ChoicesTold::Together`: told once the steps are done, never before.
    kept: Vec<Event>,
    /// The same choices as the frame says them while the next player is asked (`Frame::secret`).
    secret: Vec<SecretChoice>,
}

/// What a run knows of the events it judges whole (`Cx::one_event`): what happens at one time - a move of several objects, a
/// check of state-based actions - is worked out, replacement effects and what they ask included, against the game as it is
/// before any of it happens (CR 603.10a, 614.12, 616.1, 704.3).
#[derive(Clone, Copy, Debug)]
pub(crate) struct OneEvent {
    /// How many times the run has begun one or ended one: with the answers given, which point of the run this is.
    pub count: u32,
    /// Where the one being worked out began, if any: the point of the run a player who concedes at one of its questions leaves
    /// the game at (`Frame::leave_at`).
    pub began: Option<(u32, u32)>,
    /// Where the history stood there.
    pub log: usize,
    /// How many moves are being planned, one within another (`ops::move_together`), entries worked out before their move or
    /// the tokens' creation (`Cx::working_out`), and costs being paid part by part (`ops::pay_bottom_cost`): an event within the
    /// planning of another, or a part of such a cost, is no end of it.
    pub planning: u32,
}

impl OneEvent {
    pub const NONE: OneEvent = OneEvent { count: 0, began: None, log: 0, planning: 0 };
}

/// Which keyword's cost a spell is cast for, and whether it has flashback (CR 118.9, 702.34a): `Game::cast_for`.
#[derive(Clone, Copy)]
pub(crate) struct CastFor {
    pub(crate) spell: ObjectId,
    /// The keyword whose cost it is cast for, if any: what a change of "flashback costs", "blitz costs" or of a spell "cast this
    /// way" asks (`Query::casting_for`).
    pub(crate) kind: Option<WayKind>,
    /// The mana of that cost, with no additional cost and its symbols as announced so far: what a change of that keyword's costs
    /// may take off (`CostDelta::less_of_keyword`).
    pub(crate) cost: ManaCost,
    /// Its card had flashback in the graveyard it is cast from, whatever cost it is cast for, or the spell is cast for a flashback
    /// cost, as an Adventure is whose creature card has no flashback itself (`ManaPayment::Spell`).
    pub(crate) had_flashback: bool,
}

/// A spell being cast (`Game::casting`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Casting {
    pub player: PlayerId,
    pub spell: ObjectId,
    /// The mana its caster may spend as though it were mana of any color to cast it (`CastTerms::colorless_as_any_color`,
    /// `snow_as_any_color`): kept while it is being cast, for each payment of it and each judgment of what could pay for it.
    pub any_color_from: static_rules::AnyColorFrom,
}

/// An immediate mana ability's own declaration, final {T} cost and resolution boundaries (CR 605.3, 611.2b).
/// The records remain the authority for its interval; these are positions in that history, like a resolving frame's mark.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ManaInterval {
    source: ObjectId,
    since: u32,
    tapped_since: u32,
    resolution: u32,
    cost_objects: Vec<(CostOrigin, cantrip_api::CostPart, ObjectId)>,
    /// The spans of the history the mana abilities done within this one took up (CR 605.3b), whose events their own ends
    /// looked at for triggered mana abilities (`pay::window::activation_triggers`): not looked at again as this one ends.
    nested: Vec<(u32, u32)>,
    /// The triggered mana abilities that events of this one which look back in time triggered (CR 603.10a: a sacrifice that
    /// paid its cost), found as any triggered ability is (`settle::collect_batch`, the permanents as they were just before
    /// each event), each with the history's head as it was found: they resolve as it ends (CR 605.4a,
    /// `pay::window::activation_triggers`), never on the stack.
    found: Vec<(u32, cantrip_state::PendingTrigger)>,
}

impl ManaInterval {
    /// Whether the event at `index` of the history is one of a mana ability done within this one (`nested`). The spans are in the
    /// order of the history and never overlap, so it is a search and not a walk: a Caged Sun that is a land adds one for each time it
    /// triggers itself, until the most events a game records (RX-1).
    fn in_nested(&self, index: u32) -> bool {
        let at = self.nested.partition_point(|&(_, to)| to <= index);
        self.nested.get(at).is_some_and(|&(from, _)| from <= index)
    }
}

/// When the state triggers judge a change that records no event (CR 603.8: a state trigger "triggers as soon as the game
/// state matches the condition"): an effect beginning or ending, an object becoming a copy. Outside a resolution, at once.
/// A resolving spell or ability is a run of instructions followed in the order written (CR 608.2c), each a point of the
/// game the state triggers see once it is done, and none of them seen half done - an "each" or "all" is applied to every
/// object at once (CR 611.2c), an exchange of control's two halves together (CR 701.12a). Which calls of a card's code are
/// one instruction only its text says, so a card says it wherever it changes the game with no event more than once:
/// `Game::end_sentence` after an instruction, `Game::one_instruction` around one made of several calls. Under
/// `CANTRIP_VERIFY` a resolution that changes the game with no event twice and says neither between is refused (`unsaid`),
/// so the corpus, which runs every line of every card, finds a card that has not said it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StateCheck {
    /// How many instructions are open: the resolution itself, then each `one_instruction` (and each engine call that is one)
    /// inside it.
    depth: u8,
    /// The object whose spell or ability is resolving, at depth 1, where one is under way.
    resolving: Option<ObjectId>,
    /// A change with no event that the state triggers have not judged.
    due: bool,
    /// Such a change inside the instruction now open within the resolution (depth 2 and more).
    open: bool,
    /// Such a change by an instruction of the resolution that is done: another, before the state triggers judge it, is a
    /// second instruction the card has not said is one with it, nor apart from it.
    done: bool,
    /// An event or explicit instruction boundary judged pending changes in this
    /// callback scope, even if another change became pending afterward. Call
    /// bookkeeping only, not remembered game history (CR 603.8, 608.2c).
    judged: bool,
    /// Replacement or prevention follow-up instructions have their own causal source.
    replacement_callback: bool,
    /// An effect began in the instruction now open, and the "for as long as" durations it may have ended, with the control
    /// they gave, are not settled yet: they are once the instruction is done (`Cx::settle_begun`).
    unsettled: bool,
}

impl StateCheck {
    pub(crate) const NONE: StateCheck = StateCheck { depth: 0, resolving: None, due: false, open: false, done: false, judged: false, replacement_callback: false, unsettled: false };
}

/// The most events a game records before it is a draw (`docs/rules-exceptions.md`, RX-1): a run of play that never repeats
/// exactly and that nobody ends - a token more each time round while the other players only pass - is neither a loop the
/// rules can tell nor ever ended by them. 2,097,152 records (about 110 MB of history) is more than a thousand times the
/// longest game the bench plays (about 1,600 events), and some 40,000 rounds of a fifty-event loop played by hand.
pub const MAX_GAME_EVENTS: usize = 1 << 21;

/// With `verify`, every rollback is checked while a game has no more objects than this: twice the most any scenario but
/// a loop played out reaches (about 300).
const VERIFY_EVERY_ONE_UP_TO: usize = 512;
/// Past that, one rollback in this many is checked. A loop played to a draw makes thousands of objects (CR 400.7: every
/// zone change is a new one), and copying them all at every step made a quarter-hour of the test suite out of four
/// scenarios that play in a fraction of a second; one in 32 still checks them thousands of times.
const VERIFY_STRIDE: u32 = 32;

/// A whole copy of a game, its path's journal and the tree with it: one that can go on, or move through the tree,
/// exactly as the original would.
impl Clone for Game {
    fn clone(&self) -> Game {
        Game {
            state: self.state.clone_with_journal(),
            log: self.log.clone(),
            past: self.past.clone(),
            tree: self.tree.clone(),
            at: self.at,
            cards: self.cards,
            verify: self.verify,
            max_events: self.max_events,
            history_end: self.history_end,
            check: StateCheck::NONE,
            spells_as_cast: Default::default(),
            own_text: Default::default(), producible_path: Default::default(), hypothetical_chance: None, effect_words: Default::default(), afterward: None, devouring: None, next_copies: Vec::new(), next_texts: Vec::new(), mana_activation_x: None, mana_rider: 0, mana_interval: None, activation: None, declaring: Vec::new(),
            takeback: Default::default(),
            effect_scope: None, choices_announced: None, at_once: false, choices_waiting: Vec::new(), casting: None, cast_changes: Default::default(), cast_for: self.cast_for.clone(), asking_anew: None, one_event: OneEvent::NONE,
        }
    }
}

impl Game {
    /// A copy of the game to ask "what if" of and throw away: its state (no journal to roll back with), its history and
    /// nothing of the search tree or of a call under way - but the ability whose own text is being read is being read still
    /// (`Cx::ability_text`): what is asked of the copy is asked in the middle of it. Nothing done to it reaches the game.
    pub(crate) fn hypothetical(&self) -> Game {
        Game {
            state: self.state.clone(),
            log: self.log.clone(),
            past: self.past.clone(),
            tree: tree::Tree::new(),
            at: tree::NodeId::ROOT,
            cards: self.cards,
            verify: false,
            max_events: self.max_events,
            history_end: self.history_end,
            check: StateCheck::NONE,
            spells_as_cast: Default::default(),
            own_text: self.own_text.clone(), producible_path: Default::default(), hypothetical_chance: None,
            effect_words: self.effect_words.clone(), afterward: None, devouring: None, next_copies: Vec::new(), next_texts: Vec::new(), mana_activation_x: None, mana_rider: 0, mana_interval: None, activation: None, declaring: Vec::new(),
            takeback: Default::default(),
            effect_scope: None, choices_announced: None, at_once: false, choices_waiting: Vec::new(), casting: None, cast_changes: Default::default(), cast_for: self.cast_for.clone(), asking_anew: None, one_event: OneEvent::NONE,
        }
    }

    /// A copy made by `hypothetical`, its state rolled back to where it was made, readied for another run from there: the
    /// bookkeeping of a call as `hypothetical` begins it, what the call it was made in was reading (`own_text`,
    /// `effect_words`) as it was then, and the state triggers standing as `check` (`speculate::Trial`).
    pub(crate) fn hypothetical_again(&mut self, own_text: bool, effect_words: Option<EffectText>, check: StateCheck) {
        self.tree = tree::Tree::new();
        self.at = tree::NodeId::ROOT;
        self.check = check;
        self.spells_as_cast = Default::default();
        self.own_text.set(own_text);
        self.producible_path = Default::default();
        self.hypothetical_chance = None;
        self.effect_words.set(effect_words);
        self.afterward = None;
        self.devouring = None;
        self.next_copies.clear();
        self.next_texts.clear();
        self.mana_activation_x = None;
        self.mana_rider = 0;
        self.mana_interval = None;
        self.activation = None;
        self.declaring.clear();
        self.takeback = Default::default();
        self.effect_scope = None;
        self.choices_announced = None;
        self.at_once = false;
        self.choices_waiting.clear();
        self.casting = None;
        self.cast_changes.get_mut().clear();
        self.cast_for.set(None);
        self.asking_anew = None;
        self.one_event = OneEvent::NONE;
    }
}

/// What dealing a game needs.
#[derive(Clone, Debug)]
pub struct Setup {
    /// Each seat's deck, top of the library first.
    pub decks: Vec<Vec<CardId>>,
    /// Each seat's sideboard: the cards it owns outside the game (CR 100.4, 400.11a, 108.3b), which effects that bring a
    /// card into the game from outside it choose among. A seat with no entry has none.
    pub sideboards: Vec<Vec<CardId>>,
    /// In a Limited game, the basic land cards the event supplies: a Limited sideboard holds any number of each (Magic
    /// Tournament Rules; North Wind Avatar's ruling), so each seat always has one of each outside the game. Empty otherwise.
    pub basic_lands_outside: Vec<CardId>,
    /// Each seat's companion, chosen as the deck was built: a card with companion it owns outside the game, dealt into its
    /// sideboard beside the cards there (CR 400.11a). It is revealed before the game if the starting deck fulfils its
    /// condition (CR 103.2b); otherwise it is a sideboard card like any other. A seat with no entry, or None, has none.
    pub companions: Vec<Option<CardId>>,
    /// The minimum deck size of the game's format, as the server that deals it says (CR 100.2a: sixty in Constructed; 100.2b:
    /// forty in Limited): what a companion's condition reads as "the minimum deck size" (Yorion, Sky Nomad).
    pub minimum_deck_size: u32,
    pub seed: u64,
    /// Shuffle the libraries and play the real start of a game (CR 103): who goes first, mulligans. Without it the
    /// libraries stay in the order given, the first seat goes first and both opening hands are dealt and kept, as a
    /// scenario wants.
    pub shuffle: bool,
    /// With `shuffle` off: still ask who goes first and offer mulligans (a scenario's `[Opening]`), this seat choosing.
    pub opening_chooser: Option<PlayerId>,
    /// Whether this is a Commander game (CR 903).
    pub commander: bool,
    /// Each seat's designated commander cards, separate from its library deck.
    pub commanders: Vec<Vec<CardId>>,
    /// What a variant sets of each seat's start (CR 103.4, 103.5, 402.2, 902.3): its starting life, its hand sizes and
    /// the emblems it begins the game with. A seat with no entry starts as the format says.
    pub variant: Vec<SeatVariant>,
    /// The seats that start the game without auto-mana (`Player::manual_mana`, #3838): asked a window for mana abilities
    /// whose cost the pool covers. Every other seat has auto-mana until an action it takes says otherwise.
    pub manual_mana: Vec<PlayerId>,
}

/// What a variant sets of one seat's start, each where it differs from the format's (CR 103.4, 103.5a, 902.3-902.5).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeatVariant {
    /// The seat's starting life total (CR 103.4): otherwise 20, or 40 in Commander (CR 103.4c).
    pub starting_life: Option<i32>,
    /// The seat's starting hand size, the cards it draws for its opening hand and each mulligan (CR 103.5, 103.5a):
    /// otherwise seven. At most `Player::MOST_STARTING_HAND_SIZE`.
    pub starting_hand_size: Option<u8>,
    /// The seat's maximum hand size before any effect sets it (CR 402.2, 902.5b): otherwise seven.
    pub maximum_hand_size: Option<u32>,
    /// The emblems the seat begins the game with in the command zone, as a Vanguard player begins with their vanguard
    /// card there (CR 902.3): each a definition with no card type, whose abilities function from the command zone
    /// (CR 114.4), owned and controlled by the seat (CR 902.6). They are there before the starting player is chosen.
    pub emblems: Vec<CardId>,
}

impl SeatVariant {
    /// The largest starting hand size a variant may set (`Player::MOST_STARTING_HAND_SIZE`).
    pub const MOST_STARTING_HAND_SIZE: u8 = cantrip_state::Player::MOST_STARTING_HAND_SIZE;
}

/// A deal with nothing in it, for building on: a Freeform game, with no minimum deck size, every other field empty.
impl Default for Setup {
    fn default() -> Setup {
        Setup {
            decks: Vec::new(),
            sideboards: Vec::new(),
            basic_lands_outside: Vec::new(),
            companions: Vec::new(),
            minimum_deck_size: 0,
            seed: 0,
            shuffle: false,
            opening_chooser: None,
            commander: false,
            commanders: Vec::new(),
            variant: Vec::new(),
            manual_mana: Vec::new(),
        }
    }
}

/// An answer the engine refused. The game is as it was, the request still outstanding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejected(pub String);

/// The card code stopped: a question it is waiting on, or a cast given up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    Suspend,
    /// The player gave up the spell or ability being announced (CR 734.1): everything the frame did is undone.
    Cancel,
}

impl From<Suspend> for Stop {
    fn from(_: Suspend) -> Stop {
        Stop::Suspend
    }
}

pub(crate) type R<T> = Result<T, Stop>;

/// How a frame's run ended.
pub(crate) enum Flow {
    /// Its work is done: take it off the agenda.
    Done,
    /// It stays, to run again from its start with no answers (a priority round, between passes).
    Again,
}

impl Game {
    pub fn new(cards: &'static CardTable, setup: &Setup) -> Game {
        let players = setup.decks.len();
        let mut state = GameState::new(players, setup.seed);
        state.commander = setup.commander;
        if setup.commander {
            for seat in 0..players {
                state.update_player(PlayerId(seat as u8), |player| {
                    player.life = 40;
                    player.starting_life = 40;
                });
            }
        }
        // What a variant sets of a seat's start replaces what the format says (CR 103.4, 103.5a, 902.4, 902.5).
        for (seat, variant) in setup.variant.iter().enumerate().take(players) {
            state.update_player(PlayerId(seat as u8), |player| {
                if let Some(life) = variant.starting_life {
                    player.life = life;
                    player.starting_life = life;
                }
                if let Some(size) = variant.starting_hand_size {
                    debug_assert!(size <= cantrip_state::Player::MOST_STARTING_HAND_SIZE, "a starting hand size of {size}: the deal should have refused it");
                    player.starting_hand_size = size;
                }
                if let Some(size) = variant.maximum_hand_size {
                    player.maximum_hand_size = size;
                }
            });
        }
        for &seat in setup.manual_mana.iter().filter(|p| p.index() < players) {
            state.update_player(seat, |player| player.manual_mana = true);
        }
        state.outside_supply = setup.basic_lands_outside.clone();
        state.minimum_deck_size = setup.minimum_deck_size;
        let mut companions: Vec<(PlayerId, ObjectId)> = Vec::new();
        for (seat, deck) in setup.decks.iter().enumerate() {
            let p = PlayerId(seat as u8);
            // A shuffled library is dealt in its shuffled order, so that an object's id says nothing of where its card
            // was in the decklist. The generator draws as shuffling the dealt library would.
            // The cards with an Astrotorium card back are no part of it: they are the player's Attraction deck, which begins the
            // game in the command zone, shuffled as well (CR 718.2, 103.3a).
            let (mut attractions, mut deck): (Vec<CardId>, Vec<CardId>) = deck.iter().copied().partition(|&card| cards.get(card).attraction_lights != 0);
            if setup.shuffle {
                turn::permute(&mut state, &mut deck);
                turn::permute(&mut state, &mut attractions);
            }
            let library = deck.iter().map(|&card| (card, Zone::library(p)));
            let attractions = attractions.iter().map(|&card| (card, Zone::attraction_deck(p)));
            let sideboard = setup.sideboards.get(seat).into_iter().flatten().chain(&setup.basic_lands_outside).map(|&card| (card, Zone::sideboard(p)));
            for (card, zone) in library.chain(sideboard).chain(attractions).collect::<Vec<_>>() {
                let id = state.push_obj(Obj::new(card, p, zone));
                state.zone_push(zone, id);
            }
            if let Some(&Some(card)) = setup.companions.get(seat) {
                let id = state.push_obj(Obj::new(card, p, Zone::sideboard(p)));
                state.zone_push(Zone::sideboard(p), id);
                companions.push((p, id));
            }
            for &card in setup.commanders.get(seat).into_iter().flatten().filter(|_| setup.commander) {
                let mut commander = Obj::new(card, p, Zone::COMMAND);
                commander.commander = true;
                let id = state.push_obj(commander);
                state.update_obj(id, |obj| obj.commander_id = Some(id));
                state.zone_push(Zone::COMMAND, id);
            }
        }

        let real = setup.shuffle || setup.opening_chooser.is_some();
        let chooser = match (setup.opening_chooser, setup.shuffle) {
            (Some(p), _) => p,
            (None, true) => PlayerId(state.random(players as u32) as u8),
            (None, false) => PlayerId(0),
        };
        state.update_turn(|t| {
            t.active = chooser;
            t.starting = chooser;
            t.priority = chooser;
        });

        let mut game = Game { state, log: Vec::new(), past: Vec::new(), tree: tree::Tree::new(), at: tree::NodeId::ROOT, cards, verify: false, max_events: MAX_GAME_EVENTS, history_end: None, check: StateCheck::NONE, spells_as_cast: Default::default(), own_text: Default::default(), producible_path: Default::default(), hypothetical_chance: None, effect_words: Default::default(), afterward: None, devouring: None, next_copies: Vec::new(), next_texts: Vec::new(), mana_activation_x: None, mana_rider: 0, mana_interval: None, activation: None, declaring: Vec::new(), takeback: Default::default(), effect_scope: None, choices_announced: None, at_once: false, choices_waiting: Vec::new(), casting: None, cast_changes: Default::default(), cast_for: Default::default(), asking_anew: None, one_event: OneEvent::NONE };
        // CR 103.2b: the companion chosen as the deck was built is revealed once the starting player is known, if the starting
        // deck - the library as dealt - fulfils its condition; one that doesn't is a sideboard card, and nothing is said of it.
        for (p, id) in companions {
            if turn::eligible_companions(&game, p).contains(&id) {
                game.state.update_player(p, |pl| pl.companion_to_reveal = Some(id));
            }
        }
        // CR 902.3: a variant's emblems are in the command zone before the game begins, each seat's in turn, in the order
        // given; their abilities function from there (CR 114.4).
        for (seat, variant) in setup.variant.iter().enumerate().take(players) {
            if variant.emblems.is_empty() {
                continue;
            }
            let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            for &emblem in &variant.emblems {
                ops::begin_with_emblem(&mut cx, emblem, PlayerId(seat as u8));
            }
        }
        if real {
            game.state.frame_push(Frame::new(FrameKind::Opening));
        } else {
            // A scenario's deal: each seat's starting hand size, seven unless a variant says otherwise, in turn order, kept.
            for p in game.state.apnap().collect::<Vec<_>>() {
                let size = game.state.player(p).starting_hand_size;
                let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
                for _ in 0..size {
                    ops::draw(&mut cx, p);
                }
                game.state.update_player(p, |pl| pl.kept = true);
            }
            game.log.clear();
            // CR 103.6: a card in a hand that may begin the game on the battlefield, or be revealed, is asked before the first
            // turn, and CR 103.2b: a companion is revealed.
            let acts = |id: ObjectId| {
                let card = cards.get(game.state.obj(id).card);
                card.opening_hand.is_some() || card.opening_reveal.is_some()
            };
            // CR 103.2c: a commander's color may be chosen as it is put into the command zone.
            let begins = game.state.seats().any(|p| {
                game.state.zone(Zone::hand(p)).iter().any(|&id| acts(id))
                    || game.state.player(p).companion_to_reveal.is_some()
                    || !turn::commanders_choosing_color(&game, p).is_empty()
            });
            if begins {
                game.state.frame_push(Frame::new(FrameKind::Opening));
            }
        }
        game.state.journal.entries.clear();
        game.state.journal.base = 0;
        // The journal of the path is the tree's record of its nodes' writes (`tree`): it is never dropped.
        game.state.journal.holds = 1;
        game
    }

    /// The question the game is waiting on, if any.
    /// Pool assignments that leave a complete payment in the pool, for shared scripted payment. This is advice:
    /// the payer's other offered assignments remain legal, and the native AI can choose each of them directly.
    pub fn viable_pool_assignments(&self, player: PlayerId, remaining: &ManaCost, options: &[ActionOption]) -> Vec<usize> {
        pay::mana::viable_pool_assignments(&self.state, player, remaining, options, &self.mana_told_apart(player))
    }

    pub fn pending(&self) -> Option<&Request> {
        self.state.agenda.last().and_then(|f| f.pending.as_ref())
    }

    pub fn is_over(&self) -> bool {
        self.state.is_over()
    }

    /// Successful casts of this commander from the command zone, including spells countered after casting.
    pub fn commander_cast_count(&self, commander: ObjectId) -> u32 {
        let Some(identity) = self.state.obj(commander).commander_id.or_else(|| crate::merge::commander_ids(&self.state, commander).into_iter().find(|&id| id != ObjectId::NONE)) else { return 0 };
        self.history().commander_casts_from_command_zone(&self.state, identity)
    }

    /// Actual combat damage dealt to `player` by this physical commander, across all zone changes.
    pub fn commander_damage(&self, commander: ObjectId, player: PlayerId) -> u32 {
        let Some(identity) = self.state.obj(commander).commander_id.or_else(|| crate::merge::commander_ids(&self.state, commander).into_iter().find(|&id| id != ObjectId::NONE)) else { return 0 };
        self.history().commander_damage_to(&self.state, identity, player)
    }

    /// Runs until the game asks something or ends.
    pub fn run(&mut self) {
        // What read the history before this run (a view of the game built between answers) is none of the rules' business.
        cantrip_api::history::take_reads();
        loop {
            if self.state.is_over() {
                return;
            }
            if self.state.agenda.is_empty() {
                turn::next_step(self);
                continue;
            }
            let at = self.state.agenda.len() - 1;
            if self.state.agenda[at].pending.is_some() {
                return;
            }
            // RX-1: a game as long as the engine records is a draw, between two frames, so that no frame is left half done.
            if self.recorded() >= self.max_events {
                let mut cx = Cx { g: self, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
                ops::end_game(&mut cx, Outcome::Draw);
                cx.record(Event::GameDrawn { reason: DrawReason::EventLimit });
                return;
            }

            let mark = self.state.mark();
            let log_mark = self.log.len() as u32;
            {
                let frame = &mut self.state.agenda[at];
                frame.mark = mark.0;
                frame.log_mark = log_mark;
            }
            let before = if self.verifying(mark.0) { Some(self.state.clone()) } else { None };
            self.takeback.reset();

            let kind = self.state.agenda[at].kind;
            // No instruction is open as a frame begins, even after a host caught a panic in one (`effect_scope`), and no
            // ability's text is being read (`Cx::own_text`, `Cx::ability_text`).
            self.effect_scope = None;
            self.own_text.set(false);
            self.effect_words.set(None);
            self.choices_announced = None;
            self.at_once = false;
            self.choices_waiting.clear();
            self.casting = None;
            self.cast_changes.get_mut().clear();
            self.cast_for.set(None);
            // A declaration a run stopped in is declared again by that run (`turn::declare_attackers`); after `Game::goto` left it
            // for another position it is none.
            self.declaring.clear();
            self.one_event = OneEvent::NONE;
            let began = self.state.began;
            let (flow, asked_at) = {
                let mut cx = Cx { g: self, frame: at, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
                let flow = match kind {
                    FrameKind::Opening => turn::opening(&mut cx),
                    FrameKind::BeginStep => turn::begin_step(&mut cx),
                    FrameKind::EmptyMana => turn::empty_mana_step(&mut cx),
                    FrameKind::Priority => turn::priority(&mut cx),
                    FrameKind::Settle => settle::settle(&mut cx),
                    FrameKind::Act { player } => actions::act(&mut cx, player),
                    // A card's effect is a run of instructions, each judged by the state triggers once it is done
                    // (`StateCheck`; CR 603.8, 608.2c, 611.2c), never half-done.
                    FrameKind::Resolve { .. } => {
                        // A staged run goes on with what an earlier stage changed and the state triggers have not judged.
                        let carried = cx.s().agenda[at].unjudged;
                        if carried {
                            cx.st().update_frame(at, |f| f.unjudged = false);
                        }
                        let resolving = cx.resolving().map(|item| item.object);
                        cx.g.check = StateCheck { depth: 1, resolving, due: carried, open: false, done: carried, judged: false, replacement_callback: false, unsettled: false };
                        let flow = resolve::resolve(&mut cx);
                        let check = std::mem::replace(&mut cx.g.check, StateCheck::NONE);
                        // What changed before the resolution restarted the game (CR 728) is no matter for the state triggers of a game
                        // that is over; the new one's opening comes first.
                        if check.due && cx.s().began == began {
                            match flow {
                                Ok(_) => settle::state_triggers_now(&mut cx),
                                // A staged run stopped at its question keeps what it did (`Game::ask_then`): the change is
                                // judged as the run goes on, as if it had never stopped. A run that is redone from its
                                // start when answered makes it again.
                                Err(Stop::Suspend) if cx.s().agenda.get(at).is_some_and(|f| f.staged) => {
                                    cx.st().update_frame(at, |f| f.unjudged = true);
                                }
                                Err(_) => {}
                            }
                        }
                        flow
                    }
                };
                (flow, cx.asked_at)
            };
            // Whoever read one ability's text gave it back, however the frame ended - done, refused or stopped at a question,
            // which its answer redoes from the start: between frames, where the game is copied, searched and shown, none is read.
            debug_assert!(!self.own_text.get() && self.effect_words.get().is_none(), "an ability's text is still being read after {kind:?}");

            loops::after_frame(&mut self.state);
            // A question was asked and the run went on regardless: its work is thrown away and redone when it is answered.
            let flow = match flow {
                Ok(_) if self.state.agenda.get(at).is_some_and(|f| f.pending.is_some()) => {
                    // The run went on past a question it could not stop at (a replacement effect asking which
                    // applies first, or a question of what one does instead): it is redone with the answer, so what it
                    // did after the question is undone now, and the question is asked of the position it was asked in,
                    // as a run that stops at its question leaves it - the cards a replacement effect drew before it
                    // asked which to discard are still there to be chosen.
                    let Frame { pending, log_kept: kept, leave_at, secret, .. } = self.state.agenda[at].clone();
                    let (back_to, log_to) = asked_at.unwrap_or((mark, log_mark as usize));
                    self.state.revert(back_to);
                    self.log.truncate(log_to);
                    self.state.update_frame(at, |f| {
                        f.pending = pending;
                        f.log_kept = kept.min(log_to as u32);
                        f.leave_at = leave_at;
                        f.secret = secret;
                    });
                    Err(Stop::Suspend)
                }
                // The same, for a run that went on past such a question (the return of a card exiled "until", CR 610.3) and
                // then stopped at another point that asks, which finds the question waiting: it too is put to the position
                // it was asked in, the answer judged there. A run that stopped at its question is there already.
                Err(Stop::Suspend)
                    if let Some((back_to, log_to)) = asked_at
                        && (back_to != self.state.mark() || log_to != self.log.len())
                        && self.state.agenda.get(at).is_some_and(|f| f.pending.is_some() && !f.staged) =>
                {
                    let Frame { pending, log_kept: kept, leave_at, secret, .. } = self.state.agenda[at].clone();
                    self.state.revert(back_to);
                    self.log.truncate(log_to);
                    self.state.update_frame(at, |f| {
                        f.pending = pending;
                        f.log_kept = kept.min(log_to as u32);
                        f.leave_at = leave_at;
                        f.secret = secret;
                    });
                    Err(Stop::Suspend)
                }
                other => other,
            };
            match flow {
                Ok(Flow::Done) => {
                    self.state.frame_remove(at);
                }
                Ok(Flow::Again) => {
                    let f = &self.state.agenda[at];
                    if !f.answers.is_empty() || !f.conceded.is_empty() {
                        self.state.update_frame(at, |f| {
                            f.answers.clear();
                            f.conceded.clear();
                        });
                    }
                }
                Err(Stop::Suspend) => {
                    if let Some(before) = before {
                        // Rolling back the run must give back exactly the state it started from.
                        let mut probe = self.state.clone_with_journal();
                        probe.rollback(mark);
                        assert!(probe == before, "a rollback did not restore the state: some write was not journalled");
                    }
                    // A staged run that stopped with nothing to ask (a cost a player who left would have paid, CR 800.4f)
                    // goes on at its next stage. One that restarted the game (CR 728) waits for the new one's opening.
                    if self.state.agenda.get(at).is_some_and(|f| f.staged && f.pending.is_none()) || self.state.began != began {
                        continue;
                    }
                    return;
                }
                Err(Stop::Cancel) => {
                    // Everything the announcement did is undone (CR 734.1) but the mana abilities that may not be
                    // (`takeback`), and the frame goes.
                    let cursor = self.state.agenda[at].answers.len();
                    let mut cx = Cx { g: self, frame: at, cursor, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
                    takeback::take_back(&mut cx, mark, log_mark as usize, takeback::Since::default());
                    self.state.frame_remove(at);
                }
            }
            {
                let mut cx = Cx { g: self, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
                library_visibility::sync(&mut cx);
            }
            self.forget();
        }
    }

    /// Answers the outstanding request and runs on.
    pub fn answer(&mut self, request: u32, player: PlayerId, answer: Answer) -> Result<(), Rejected> {
        let Some(at) = self.state.agenda.len().checked_sub(1) else {
            return Err(Rejected("nothing is being asked".into()));
        };
        let Some(pending) = self.state.agenda[at].pending.clone() else {
            return Err(Rejected("nothing is being asked".into()));
        };
        if pending.id != request {
            return Err(Rejected(format!("request {request} is not outstanding (request {} is)", pending.id)));
        }
        if pending.player != player {
            return Err(Rejected(format!("request {request} is not for {player:?}")));
        }
        // An answer given here before leads to the node it made: the working state goes there, nothing is replayed.
        if let Some(child) = self.tree.child(self.at, request, player, &answer) {
            self.goto(child);
            return Ok(());
        }
        validate::check(self, &pending, &answer)?;
        // A required cast's choice that has already led to an attempt that could not be completed (`required`).
        if required::refuses(self, at, &pending.kind, &answer) {
            return Err(Rejected("that choice can't complete the cast, which has to be made: choose another".into()));
        }
        let here = self.marks();
        self.tree.close(self.at, here);
        // A run answered without stages is redone from its start, so the events it had recorded are thrown away and
        // the child's begin where the run did, the child keeping them to give back to its parent; the journal only grows (a
        // revert appends the inverse entries).
        let (child_start, displaced) = if self.state.agenda[at].staged {
            (here, &self.log[..0])
        } else {
            let log_mark = self.state.agenda[at].log_mark as usize;
            ((here.0, self.past.len() + log_mark), &self.log[log_mark..])
        };
        let child = self.tree.add(self.at, (request, player, answer.clone()), child_start, displaced);

        let frame = &self.state.agenda[at];
        if frame.staged && let Some(waiting) = frame.stand_in.clone() {
            // The controller has chosen who makes the choice a player who left was asked (CR 800.4g): it is asked of them.
            let (next, kind, words) = *waiting;
            let chosen = match answer {
                Answer::Player(p) => p,
                _ => pending.player,
            };
            loops::asked(&mut self.state, &kind);
            let id = self.state.request_id();
            self.state.update_frame(at, |f| {
                f.stand_in = None;
                f.next_stage = next;
                f.pending = Some(Request { id, player: chosen, kind, may_cancel: false, words });
            });
        } else if frame.staged {
            let next = frame.next_stage;
            self.state.update_frame(at, |f| {
                f.pending = None;
                f.answers = vec![(Some(player), answer)];
                f.stage = next;
            });
        } else {
            let mark = Mark(frame.mark);
            let log_mark = frame.log_mark as usize;
            let mut answers = frame.answers.clone();
            answers.push((Some(player), answer));
            self.state.revert(mark);
            self.log.truncate(log_mark);
            self.state.update_frame(at, |f| f.answers = answers);
        }
        self.run();
        self.at = child;
        if self.verifying(child.0) {
            // Up to the node the answer was given at and back: the working state must come back exactly. The step
            // takes the history back only to where the child began (`goto` splits it off there) and puts it back, so
            // its length and that tail are what can change; copying the whole history at every answer made a long
            // game quadratic (a 256-round loop to a draw took a minute).
            let from = self.tree.start(child).1;
            let (state, len, tail) = (self.state.clone(), self.recorded(), self.recorded_from(from));
            // The journal as the answer wrote it, from where the child began: coming back down journals each write's
            // undo entry again from the entry that redoes it (`GameState::step_forward`), and the journal made again
            // must undo to the same states as the one written, entry by entry.
            let child_mark = self.tree.start(child).0;
            let mut written = self.state.clone_with_journal_from(child_mark);
            let parent = self.tree.parent(child).expect("a parent");
            self.goto(parent);
            assert_eq!(self.recorded(), here.1, "going back up to the node the answer was given at did not restore its history");
            self.goto(child);
            assert!(
                self.state == state && self.recorded() == len && self.recorded_from(from) == tail,
                "moving through the game tree did not restore the position"
            );
            let mut redone = self.state.clone_with_journal_from(child_mark);
            assert_eq!(written.mark(), redone.mark(), "coming back down did not journal as many entries as the answer wrote");
            // The frames' marks too, which are no part of a position's equality: an answer reverts to them.
            let marks = |s: &GameState| s.agenda.iter().map(|f| (f.mark, f.log_mark)).collect::<Vec<_>>();
            for mark in (child_mark.0..redone.mark().0).rev() {
                written.rollback(Mark(mark));
                redone.rollback(Mark(mark));
                assert!(
                    written == redone && marks(&written) == marks(&redone),
                    "the journal made again coming back down does not undo to the states the answer's did"
                );
            }
        }
        Ok(())
    }

    /// Whether this rollback is checked (`verify`): every one in a game of ordinary size, one in `VERIFY_STRIDE` in a
    /// bigger one, picked by `tick` (the journal mark or the node), so a run checks the same ones every time.
    fn verifying(&self, tick: u32) -> bool {
        self.verify && (self.state.objects.len() <= VERIFY_EVERY_ONE_UP_TO || tick % VERIFY_STRIDE == 0)
    }

    /// Where the working state's path ends now: the journal mark and how many events have been recorded.
    fn marks(&self) -> (Mark, usize) {
        (self.state.mark(), self.recorded())
    }

    /// How many events have been recorded, those of the games before a restart included (`past`): a place on the game-log tree's
    /// path, or in what one who watches the game has been told.
    pub fn recorded(&self) -> usize {
        self.past.len() + self.log.len()
    }

    /// The event at the place `at` (`recorded`), whichever game it is of.
    pub fn recorded_at(&self, at: usize) -> Option<&Record> {
        self.past.get(at).or_else(|| self.log.get(at.checked_sub(self.past.len())?))
    }

    /// The events from the place `from` (`recorded`) on, whichever game they are of.
    pub fn recorded_from(&self, from: usize) -> Vec<Record> {
        let (past, log) = (&self.past[from.min(self.past.len())..], &self.log[from.saturating_sub(self.past.len()).min(self.log.len())..]);
        [past, log].concat()
    }

    /// Takes the events from the place `from` (`recorded`) on off the history.
    fn split_history(&mut self, from: usize) -> Vec<Record> {
        if from >= self.past.len() {
            return self.log.split_off(from - self.past.len());
        }
        let mut events = self.past.split_off(from);
        events.append(&mut self.log);
        events
    }

    /// Parts the history between the present game and those before it as the state says it is parted (`GameState::began`), after the
    /// game-log tree has moved the two across a restart.
    fn part_history(&mut self) {
        let began = self.state.began.records as usize;
        if self.past.len() == began {
            return;
        }
        self.past.append(&mut self.log);
        self.log = self.past.split_off(began);
    }

    /// Moves the working state to `target` through the tree (`tree`): undoes up to the common ancestor and redoes down
    /// to it. No state is copied.
    pub fn goto(&mut self, target: tree::NodeId) {
        if target == self.at {
            return;
        }
        let here = self.marks();
        self.tree.close(self.at, here);
        let from = self.tree.path(self.at);
        let to = self.tree.path(target);
        let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
        for &node in from[shared..].iter().rev() {
            let (mark, events_from) = self.tree.start(node);
            let redos = self.state.step_back(mark);
            let events = self.split_history(events_from);
            self.log.extend_from_slice(self.tree.displaced(node));
            self.part_history();
            self.tree.put_away(node, redos, events);
        }
        for &node in &to[shared..] {
            let (redos, events) = self.tree.take_back(node);
            self.state.step_forward(redos);
            // What the node's run threw away was recorded since that run began, so in the game it began in.
            self.log.truncate(self.tree.start(node).1 - self.past.len());
            self.log.extend(events);
            self.part_history();
        }
        self.at = target;
        // Searches that waited where the game was are none of the position it is at now.
        self.takeback.searching.clear();
    }

    /// Lets go of the tree's nodes that are not on the way to one of `keep` or to where the game is (`tree::Tree::prune`):
    /// for a search's fork whose search will only ever go back to those (`cantrip_ai::search`, a kept tree re-rooted).
    /// An answer that led to a node let go is played out again when it is given again, to the same position; its
    /// requests are then asked under new ids, the request counter being no part of a position. The nodes let go.
    pub fn prune(&mut self, keep: &[tree::NodeId]) -> usize {
        let mut keep = keep.to_vec();
        keep.push(self.at);
        self.tree.prune(&keep)
    }

    /// The game ends from outside its rules with `outcome`, whatever is being asked of whom: a draw its players agree to (CR
    /// 104.4a), or a match clock or an abandoned table ending it (`docs/rules-exceptions.md`, RX-4). Its end reveals what
    /// every end does (CR 708.9, `ops::end_game`), and nothing more is asked. Nothing for a game already over.
    pub fn end(&mut self, outcome: Outcome) {
        if self.state.is_over() || outcome == Outcome::InProgress {
            return;
        }
        let mut cx = Cx { g: self, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        ops::end_game(&mut cx, outcome);
    }

    /// `player` concedes (CR 104.3a), whatever is being asked of whom: they leave the game at once (`ops::concede`), after
    /// everything that has already happened. A run waiting on a question keeps the concession at the point it came
    /// (`Frame::conceded`): its replays redo the work done before it exactly and leave the game for the player there, and the
    /// question is asked again if it still is. While what happens at one time is being worked out, that point is before it
    /// (`Cx::one_event`). The conceding player's own announcement is not wound back: what it has done
    /// stands (mana abilities activated, their triggers) and leaving the game takes their objects (CR 800.4a). A run written
    /// in stages is not replayed: the player leaves at once, and a question it was asking them is made by another player,
    /// or not at all for a cost (CR 800.4f-h, `cantrip_state::stand_in`).
    pub fn concede(&mut self, player: PlayerId) {
        if self.state.player(player).lost || self.state.is_over() {
            return;
        }
        let mut now = true;
        let mut staged_at = None;
        if let Some(at) = self.state.agenda.len().checked_sub(1)
            && self.state.agenda[at].pending.is_some()
        {
            let frame = self.state.agenda[at].clone();
            if frame.kind == (FrameKind::Act { player }) {
                self.state.frame_remove(at);
            } else if frame.staged {
                staged_at = Some(at);
            } else {
                // Wound back as an answer winds it, the concession kept where it came: the replay does the rest.
                self.state.revert(Mark(frame.mark));
                self.log.truncate(frame.log_mark as usize);
                // One that came as an event was worked out comes before it (`Cx::one_event`): what was answered for it until then
                // was about a game that is no more, and is asked again.
                let (answers, events) = frame.leave_at;
                self.state.update_frame(at, |f| {
                    f.pending = None;
                    f.answers.truncate(answers as usize);
                    f.conceded.push((answers, events, player));
                });
                now = false;
            }
        }
        if now {
            let mut cx = Cx { g: self, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            ops::concede(&mut cx, player);
        }
        // A staged run's question is put again without what left with them (CR 800.4a), to whoever makes it now (CR 800.4f-h): the
        // one a choice of who makes it was about too, that choice being worked out anew.
        if let Some(at) = staged_at
            && !self.state.is_over()
        {
            let frame = self.state.agenda[at].clone();
            let Request { player: asked, kind, words, .. } = frame.pending.expect("a question");
            let (next, asked, kind, words) = match frame.stand_in {
                Some(waiting) => (waiting.0, player, waiting.1, waiting.2),
                None => (frame.next_stage, asked, kind, words),
            };
            let mut cx = Cx { g: self, frame: at, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            match cx.without_departed(asked, kind, false) {
                Ok(kind) => cx.ask_staged(next, asked, kind, words),
                Err(answer) => cx.staged_unasked(next, answer),
            }
        }
        self.forget();
        self.run();
        // The replay came to the point the concession was kept at: nobody is asked while a player who conceded is in the game.
        debug_assert!(self.state.is_over() || self.state.player(player).lost, "{player:?} conceded and is still in the game");
    }

    /// Drops journal entries nothing can roll back to: everything before the oldest run still waiting, when no
    /// checkpoint is held.
    fn forget(&mut self) {
        if self.state.journal.holds > 0 {
            return;
        }
        let oldest = self.state.agenda.iter().filter(|f| f.pending.is_some() || !f.answers.is_empty()).map(|f| f.mark).min();
        let keep = oldest.unwrap_or_else(|| self.state.mark().0);
        self.state.forget_before(Mark(keep));
    }

    /// The node the game is at, for a search to come back to with [`Game::goto`].
    pub fn checkpoint(&self) -> tree::NodeId {
        self.at
    }

    /// A copy of the game for a search to play on: the working state, the journal back only as far as a run still
    /// waiting can be redone from (what `forget` keeps), the history, and a tree of its own rooted here. It answers,
    /// cancels and moves through its tree as the game would, at or after the fork and never before it: its tree's ids
    /// begin past the game's, so `goto` to a node of the true past panics. Costs the state and the journal's tail, not
    /// the game so far. The generator is the game's own; [`Game::reseed`] gives it another.
    pub fn fork_for_search(&self) -> Game {
        let waiting = self.state.agenda.iter().filter(|f| f.pending.is_some() || !f.answers.is_empty()).map(|f| f.mark).min();
        let floor = Mark(waiting.unwrap_or(self.state.mark().0));
        let state = self.state.clone_with_journal_from(floor);
        let root = self.tree.next();
        let tree = tree::Tree::rooted(root, (state.mark(), self.recorded()));
        Game { state, log: self.log.clone(), past: self.past.clone(), tree, at: root, cards: self.cards, verify: self.verify, max_events: self.max_events, history_end: None, check: StateCheck::NONE, spells_as_cast: Default::default(), own_text: Default::default(), producible_path: Default::default(), hypothetical_chance: None, effect_words: Default::default(), afterward: None, devouring: None, next_copies: Vec::new(), next_texts: Vec::new(), mana_activation_x: None, mana_rider: 0, mana_interval: None, activation: None, declaring: Vec::new(), takeback: Default::default(), effect_scope: None, choices_announced: None, at_once: false, choices_waiting: Vec::new(), casting: None, cast_changes: Default::default(), cast_for: Default::default(), asking_anew: None, one_event: OneEvent::NONE }
    }

    /// Gives the game's generator another seed (`GameState::reseed`): a fork for search that must not shuffle or roll
    /// as the real game will.
    pub fn reseed(&mut self, seed: u64) {
        self.state.reseed(seed);
    }

    /// Asks the waiting question again, of the position as it is now: for a fork whose hidden cards were dealt anew
    /// (`rebind_hidden`, `GameState::reorder_library`) after the question was put to the real ones - a priority's
    /// options, the cards a choice is among, and whatever the run did before it asked. The run that asked is rolled
    /// back to where it began and run again, the answers it was given replayed, as an answer would. A question asked
    /// between the stages of a staged frame (`ask_then`) is left as it was asked: its stage cannot be run again. Only
    /// on a fork still at its root.
    pub fn ask_again(&mut self) {
        assert_eq!(self.tree.len(), 1, "asking again in a game whose tree has left its root");
        assert_ne!(self.tree.root(), tree::NodeId::ROOT, "only a game forked for search (`fork_for_search`) is dealt anew");
        let Some(at) = self.state.agenda.len().checked_sub(1) else { return };
        let frame = &self.state.agenda[at];
        if frame.pending.is_none() || frame.staged {
            return;
        }
        let (mark, log_mark) = (Mark(frame.mark), frame.log_mark as usize);
        self.state.revert(mark);
        self.log.truncate(log_mark);
        self.state.update_frame(at, |f| f.pending = None);
        self.run();
    }

    /// Gives a hidden object another card, for a search's world (`cantrip_ai::determinize`): `id` and the rows it
    /// became from (`chain`, `id` first, every one of them hidden from the player the world is for). Only on a fork
    /// still at its root (`fork_for_search`): the rebind is no part of the journal (`GameState::rebind_hidden`), and a
    /// node the fork's tree had left would bring the old cards back. The history's records of those objects' abilities
    /// are rewritten too (a face-down spell's, a hidden card's ability activated from a hand).
    pub fn rebind_hidden(&mut self, chain: &[ObjectId], card: CardId) {
        assert_eq!(self.tree.len(), 1, "rebinding a hidden object of a game whose tree has left its root");
        assert_ne!(self.tree.root(), tree::NodeId::ROOT, "only a game forked for search (`fork_for_search`) is dealt anew");
        let old = self.state.obj(chain[0]).card;
        if old == card {
            return;
        }
        let mut abilities = vec![(old, card)];
        let (old_back, new_back) = (self.cards.face(old, true), self.cards.face(card, true));
        if old_back != old {
            abilities.push((old_back, new_back));
        }
        let statics = [card, new_back].iter().any(|c| self.cards.statics[c.0 as usize]);
        self.state.rebind_hidden(chain, card, &abilities, statics);
        // The rows an object left as it moved while hidden that showed its face (CR 400.7) show the new card's, printed, as
        // a hidden card is. A face-down object's show its face-down values, the world's too.
        let old_faces: Vec<CardId> = abilities.iter().map(|&(from, _)| from).collect();
        let old_names: Vec<&'static str> = old_faces.iter().map(|&c| self.cards.get(c).name).collect();
        let shows = |l: &LastKnown| old_names.contains(&l.name) || l.abilities.iter().flatten().any(|a| old_faces.contains(&a.card));
        let rows: Vec<(ObjectId, LastKnown)> = self
            .state
            .hidden_rows_showing(chain, shows)
            .into_iter()
            .map(|id| {
                let face = self.cards.face(card, self.state.obj(id).transformed);
                let c = layers::chars_as_face(&self.cards, &self.state, &self.log, id, face);
                let mana_value = cantrip_api::mana_value_of(&|c| self.cards.get(c), &self.state, id, &c);
                let row = LastKnown {
                    id,
                    commander_ids: self.state.obj(id).commander_id.map_or([ObjectId::NONE; 8], |id| [id, ObjectId::NONE, ObjectId::NONE, ObjectId::NONE, ObjectId::NONE, ObjectId::NONE, ObjectId::NONE, ObjectId::NONE]),
                    card: c.card,
                    text: c.text,
                    controller: self.state.obj(id).controller,
                    token: self.state.obj(id).token,
                    name: c.name,
                    name_and_cost: NameAndCost::PRINTED,
                    supertypes: c.supertypes,
                    types: c.types,
                    subtypes: c.subtypes,
                    colors: c.colors,
                    power: c.power,
                    toughness: c.toughness,
                    base_power: c.base_power,
                    base_toughness: c.base_toughness,
                    keywords: c.keywords,
                    toxic: c.toxic,
                    protection: c.protection_colors(),
                    protection_color_counts: c.protection_color_counts,
                    protection_players: c.protection_players,
                    protection_types: c.protection_card_types(),
                    protection_rare: c.protection_rare,
                    protection_name: c.protection_name,
                    spell: c.spell,
                    protection_colored_spells: c.protection_colored_spells,
                    protection_spell_types: c.protection_spell_types,
                    protection_snow: c.protection_snow,
                    corrupted: c.corrupted,
                    protection_corrupted: c.protection_corrupted,
                    ring_bearer: c.ring_bearer,
                    protection_ring_bearers: c.protection_ring_bearers,
                    protection_spells: c.protection_spells,
                    protection_cast_this_turn: c.protection_cast_this_turn,
                    protection_everything: c.protection_everything,
                    hexproof_from: c.hexproof_from,
                    must_attack: c.must_attack,
                    attacking: false,
                    attacked: Target::None,
                    enchanted: false,
                    attached: false,
                    modified: false,
                    suspected: false,
                    goaded: false,
                    cant_be_enchanted: false,
                    producible: None,
                    blocking: false,
                    alone_in_combat: false,
                    blocked_creatures: Default::default(),
                    blocking_creatures: Default::default(),
                    banded_creatures: Default::default(),
                    mana_value,
                    abilities: c.abilities,
                    words: Words::NONE,
                    madness: self.cards.get(c.card).madness.is_some(),
                };
                (id, row)
            })
            .collect();
        self.state.rebind_hidden_rows(chain, &rows, shows);
        let patch = |source: ObjectId, ability: &mut AbilityRef| {
            if chain.contains(&source)
                && let Some(&(_, to)) = abilities.iter().find(|(from, _)| *from == ability.card)
            {
                ability.card = to;
            }
        };
        for record in &mut self.log {
            if let Cause::Ability { source, ability, .. } = &mut record.cause {
                patch(*source, ability);
            }
            match &mut record.event {
                Event::TokenCreatedByAbility { by, ability, .. } => {
                    patch(by.object, ability);
                    if chain.contains(&by.object) { by.text = self.cards.linked_card(ability.card); }
                }
                Event::AbilityActivated { source, ability, .. }
                | Event::Resolved { source, ability, .. }
                | Event::Triggered { source, ability }
                | Event::AbilityTriggered { source, ability, .. }
                | Event::TriggerOnStack { source, ability, .. }
                | Event::ModesChosen { source, ability, .. }
                | Event::Done { source, ability, .. } => patch(*source, ability),
                _ => {}
            }
        }
    }

    /// Back to a node a search left from: [`Game::goto`].
    pub fn rollback(&mut self, to: tree::NodeId) {
        self.goto(to);
    }

    /// An object's characteristics.
    /// The words of the text the `index`th ability `source` has (numbered as its options are) is, for what a player is shown of
    /// it: the ability's own, where an effect gave or lent it (CR 612.3), and not its object's (`activate::ability_words`).
    pub fn ability_words(&self, source: ObjectId, index: usize) -> Words {
        if !self.state.text_changed {
            return Words::NONE;
        }
        layers::nth_ability_words(self.cards, &self.state, &self.log, source, &self.chars(source), index)
    }

    pub fn chars(&self, id: ObjectId) -> Chars {
        layers::chars(self.cards, &self.state, &self.log, id)
    }

    /// The name an object shows (its copiable values' name).
    pub fn name(&self, id: ObjectId) -> &'static str {
        self.chars(id).name
    }

    /// Whether a resolved rule about an open set applies to `id` now (CR 611.2c): the same callback as the rules ask,
    /// through the words captured when the effect began. Projections and diagnostic dumps must not ask it through the
    /// source's later text. Island Sanctuary's attack exception and Falter's blocking restriction use this interface. A rule
    /// about spells (`LastingRuleKind::about_spells`) takes in only a spell on the stack, the only object the rules ask it of;
    /// one about what a player may cast or play (`LastingRuleKind::about_plays`) takes in none.
    pub fn lasting_rule_applies(&self, effect: &ContinuousEffect, id: ObjectId) -> bool {
        let EffectKind::LastingRule { card, index, about, .. } = effect.kind else { return false };
        self.cards.get(card).lasting_rules.get(index as usize).is_some_and(|rule| {
            if rule.rule.about_plays() || (rule.rule.about_spells() && !self.state.obj(id).zone.is(ZoneKind::Stack)) {
                return false;
            }
            let reads = cast::as_cast::WithWords::effect(self, effect);
            // One about a player's next turn, or an added combat phase, takes in nothing before that begins.
            !static_rules::waits(self, effect)
                && (rule.applies)(&reads, &static_rules::lasting_asker(self, effect, RuleList::LastingRules, card, usize::from(index)), about, id)
        })
    }

    /// The name of what an object is to one who knows every card, as a script or a log does: its name (`name`), but for a
    /// card exiled face down, which has none (CR 406.3a), its card's. Never what a player is shown.
    pub fn known_name(&self, id: ObjectId) -> &'static str {
        let obj = self.state.obj(id);
        if obj.face_down_card() { self.cards.get(obj.card).name } else { self.name(id) }
    }

    /// Whether `player` can't gain life right now (CR 119.7): an effect or a static ability on the battlefield says so.
    pub fn cant_gain_life(&self, player: PlayerId) -> bool {
        static_rules::cant_gain_life(self, self.cards, player)
    }

    /// Whether a tapped permanent would stay tapped through its controller's next untap step as things stand: it doesn't
    /// untap during its controller's untap step (its own `Keyword::DoesNotUntap`, or another permanent's
    /// `CardDef::untap_bans`, CR 502.3, or a resolved effect's, `static_rules::untap_step_skips`), or a stun counter would
    /// replace its untap (CR 122.1d). Reads only: for a player choosing what to tap (`cantrip_ai::pay`); the untap step itself
    /// decides (`turn::untap_step`).
    pub fn stays_tapped(&self, id: ObjectId) -> bool {
        self.chars(id).has(Keyword::DoesNotUntap)
            || static_rules::untap_banned(self, self.cards, id)
            || static_rules::untap_step_skips(self, self.cards, id, self.state.obj(id).controller)
            || self.state.obj(id).counters(CounterKind::Stun) > 0
    }

    /// Whether a static ability on the battlefield gives `player` the keyword ability `keyword` right now (CR 702.18a: "You
    /// have shroud").
    pub fn player_has(&self, player: PlayerId, keyword: Keyword) -> bool {
        layers::player_has(self.cards, &self.state, &self.log, player, keyword)
    }

    /// What the static abilities on the battlefield give `player` protection from right now (CR 702.16: "You have protection
    /// from each of your opponents"), as the protection of `Chars::PLAYER`: none where they give none.
    pub fn player_static_protection(&self, player: PlayerId) -> Option<Chars> {
        layers::player_static_protection(self.cards, &self.state, &self.log, player)
    }

    /// The names the static abilities on the battlefield give `player` protection from right now (CR 702.16a, 201.2a: "You have
    /// protection from the chosen card name"), each once.
    pub fn player_protection_names(&self, player: PlayerId) -> Vec<&'static str> {
        layers::player_protection_names(self.cards, &self.state, &self.log, player)
    }

    /// Whether `player` can't lose life right now (CR 119.8): a static ability on the battlefield or a resolved effect says so.
    pub fn cant_lose_life(&self, player: PlayerId) -> bool {
        static_rules::cant_lose_life(self, self.cards, player)
    }

    /// Whether `player` doesn't lose the game for `reason` right now (CR 104.3): a static ability on the battlefield or a resolved
    /// effect says so.
    pub fn doesnt_lose(&self, player: PlayerId, reason: LossReason) -> bool {
        static_rules::doesnt_lose(self, self.cards, player, reason)
    }

    /// Whether `player` can't win the game right now (CR 104.2b): a static ability on the battlefield or a resolved effect says so.
    pub fn cant_win(&self, player: PlayerId) -> bool {
        static_rules::cant_win(self, self.cards, player)
    }

    /// Whether damage dealt to `player` right now is dealt as though its source had infect (CR 702.90b).
    pub fn damage_as_though_infect(&self, player: PlayerId) -> bool {
        static_rules::damage_as_though_infect(self, self.cards, player)
    }

    /// Whether `player` can't get `kind` counters right now (CR 122.1, 101.2).
    pub fn player_counters_banned(&self, player: PlayerId, kind: PlayerCounter) -> bool {
        static_rules::player_counters_banned(self, self.cards, player, kind)
    }

    /// What `creature` may attack as though it didn't have defender right now (CR 702.3b, 609.4), among the players,
    /// planeswalkers and battles its controller could attack (CR 508.1b) - an effect or a static ability on the battlefield
    /// says so of each - and whether that is every one of them. Whether it has defender at all is asked of its
    /// characteristics.
    pub fn attackable_despite_defender(&self, creature: ObjectId) -> (Vec<Target>, bool) {
        turn::attackable_despite_defender(self, self.cards, creature)
    }

    /// Whether the static abilities on the battlefield leave `creature` something to attack were its controller attacking
    /// now (CR 508.1c): "this creature can't attack unless ..." (Patchwork Beastie) forbids every attack, "creatures with
    /// flying can't attack you" (Storm, Windrider) only one on that player. A resolved "can't attack" effect is asked of
    /// the effects.
    pub fn attack_rules_allow(&self, creature: ObjectId) -> bool {
        turn::attack_rules_allow(self, self.cards, creature)
    }

    /// The parts of the mana in `player`'s pool that a rule tells apart from other mana (CR 106.3; a source, what it was as it
    /// produced the mana, and the "when that mana is spent" ability that rides it, 0 for none): mana the player spends only by
    /// choosing it, which the pool shows as that source's. While the player is asked to pay for something (`RequestKind::PayCosts`), the
    /// rules of what they pay for are asked too, as the payment asks them: the parts it offers are the parts shown.
    pub fn mana_told_apart(&self, player: PlayerId) -> Vec<cantrip_state::ManaPart> {
        let paying = match self.pending() {
            Some(Request { player: p, kind: RequestKind::PayCosts { source, .. }, .. }) if *p == player => *source,
            _ => ObjectId::NONE,
        };
        static_rules::mana_told_apart(&self.state, self.cards, player, paying)
    }

    /// Continuous public hand visibility, independent of a one-time reveal action.
    pub fn revealed_hands(&self) -> u8 {
        hand_visibility::mask(self, self.cards)
    }

    /// The cards of hands a resolved rule keeps public one by one (`LastingRuleKind::RevealedInHand`: Firestorm Phoenix) or
    /// their activated forecast ability does (CR 702.57b), beside the whole hands of `revealed_hands`.
    pub fn revealed_hand_cards(&self) -> Vec<ObjectId> {
        hand_visibility::cards(self, self.cards, &self.log)
    }

    /// Whether `player` may look at the top card of `owner`'s library any time (CR 401.2): of their own, as a permanent they control
    /// says, or of another player's, as a resolved effect does.
    pub fn may_look_at_library_top(&self, player: PlayerId, owner: PlayerId) -> bool {
        permissions::may_look_at_library_top(self, self.cards, player, owner)
    }

    /// Whether `player` may look at `id`, a face-down permanent on the battlefield, as a rule says (CR 708.5): Found Footage,
    /// Lumbering Laundry's ability. Their own they see anyway (`visibility::knows_face`).
    pub fn may_look_at_face_down(&self, player: PlayerId, id: ObjectId) -> bool {
        permissions::may_look_at_face_down(self, self.cards, player, id)
    }

    /// The top eligible for an authorized look/reveal, unless CR 401.5 keeps it hidden.
    /// This supplies timing, not permission; the caller must check the look/reveal rule.
    pub fn visible_library_top(&self, player: PlayerId) -> Option<ObjectId> {
        library_visibility::top(self, player)
    }

    /// The cards in a hand or a library that every player sees now, a reveal of them in effect (CR 701.20a): the cards a
    /// spell or ability on the stack revealed as it was announced or paid for (behold, splice), and a card whose revealing
    /// triggered an ability not yet off the stack (miracle). The card an ability was activated from there is revealed by
    /// the activation's event alone (CR 602.2a, RX-7 in `docs/rules-exceptions.md`).
    pub fn revealed_in_hidden_zones(&self) -> Vec<ObjectId> {
        let mut revealed = ops::revealed_in_hidden_zones(self);
        for player in self.state.seats() {
            if library_visibility::reveals(self, player) {
                revealed.extend(self.visible_library_top(player));
            }
        }
        revealed
    }
}

/// The view of the game a frame's run has: what card code is handed as `&mut dyn Game`.
pub(crate) struct Cx<'a> {
    pub g: &'a mut Game,
    /// The frame being run.
    pub frame: usize,
    /// How many of its answers have been taken.
    pub cursor: usize,
    /// The source of the mana ability running (CR 106.3, 605): what produces the mana it adds. None outside one, where the
    /// mana a resolving spell or ability adds is that spell's or the ability's source's.
    pub mana_source: Option<ObjectId>,
    /// A permanent about to enter the battlefield, as it would exist there (CR 614.12): what `Query::chars`,
    /// `Query::mana_value` and `Query::lost_all_abilities` answer of it while the effects that modify how it enters are judged
    /// (`ops::judged_entering`).
    pub entering: Option<ops::WouldExist>,
    /// The replacement effects that have had their one opportunity at the event whose modified event is being carried out
    /// (CR 614.5, `replace::run_then`): a card Thought Reflection's "draw two cards instead" draws meets every draw replacement
    /// but that Thought Reflection's. Empty outside one.
    pub lineage: Vec<replace::Applied>,
    /// Specific prevention receipts for the current damage formation. Nested damage calls save/restore a fresh
    /// context (CR 615.10); pure components share it. Never retained in a position or observation.
    pub damage: Option<Box<replace::DamageContext>>,
    /// Where the journal and the history stood when this run's question was asked: a run that goes on past a question it
    /// could not stop at (`ask_core`) is wound back to here, so the question is put to the position it was asked in, with
    /// the objects it names, and not to the one the run began from.
    pub asked_at: Option<(Mark, usize)>,
    /// The player whose replacement effect or mana ability is being carried out (CR 609.1, 605): the player `doer` names,
    /// over the frame's. None outside one.
    pub doer: Option<PlayerId>,
    /// The mana a permanent tapped for mana is producing (CR 106.12b), held while its mana ability's effect runs so that the
    /// replacement effects on the production meet all of it before any is added (`pay::window::activate_mana`): each addition,
    /// to whichever player's pool (Spectral Searchlight's "that player adds"). None outside such an ability, and while nothing
    /// could replace its mana.
    pub producing: Option<Vec<Produced>>,
    /// The player the last "each player" step of this run reached (`Game::still_in_game`): a question put to them until the
    /// next step reaches another is theirs as one of "each player" (`ask_core`), however many their step asks. None before any.
    pub reached: Option<PlayerId>,
}

/// One addition of mana to a pool held as part of a production (`Cx::producing`): the player whose pool it goes to, its type,
/// how much, its restriction (CR 106.6) and how long it lasts (CR 106.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Produced {
    pub to: PlayerId,
    pub mana: Mana,
    pub amount: u32,
    pub restriction: Option<ManaRestriction>,
    pub lasts: ManaLasts,
    /// What its source was as the effect added it (`ManaFrom::kinds`).
    pub kinds: SourceKinds,
}

/// The question who makes a choice a player who left the game was to make (CR 800.4g).
fn who_makes_it(source: ObjectId, candidates: Vec<PlayerId>) -> RequestKind {
    RequestKind::ChoosePlayer { source, candidates, verb: "makes the choice", amount: 0, subject: None }
}

/// What the answer to a question asked of one of several players in turn (`Game::choosing_in_turn`, announced) is published
/// as (`Event::Chose`, CR 101.4b), read from the question before it is put: its source, what an object chosen is for, and
/// what kind of answer it takes - for labelled options the card label each one is (none for a label that is no card's words:
/// a pile, a face, what the action that follows shows). Published are the objects and players chosen (nothing, of a choice
/// that allowed none) and the cards a search found, a card's labelled options, a color, a card name, a subtype, a number, a
/// "you may" answered, the effect that applies first and the event effects apply to first, and which end of a library each of
/// several things all players can see is to go to (`DistributeCards`), never their order there (CR 401.4). Not published are where
/// cards looked at in a hidden zone go (`DistributeCards`; a graveyard's order is seen in the graveyard, arranged once they are
/// there), and a "you may" about a card in a hidden zone, whose answer would say what the card is (CR 101.4a) - but
/// one asked as that card enters, which is no choice of the card: that is known, the card itself is not. A question among the
/// turns whose meaning rests on a hidden card is asked unannounced (`cantrip_mechanics::players::unannounced`). A payment is
/// published by the payment (`pay::resolution::pay_during_resolution`), and counters removed as a permanent enters
/// (`RemoveCounters`) are gone from what they were on, for every player to see.
pub(crate) struct Publishes {
    pub(crate) source: ObjectId,
    pub(crate) to: ChosenTo,
    pub(crate) shape: Shape,
}

/// The kind of answer a published question takes (`Publishes`).
pub(crate) enum Shape {
    Objects,
    Number,
    /// What it is about, where that is not the question's source.
    May(Target),
    /// A color, a card name, a subtype.
    Quality,
    /// Each label as the choice it is: a card's, in the words of the text offering it (`Label::WordedCard`) as the player is
    /// asked, or a card name.
    Options(Vec<Option<ChoiceMade>>),
    /// The effects offered, each with the number its hint names, if any (`RequestKind::ChooseReplacement`); none for one whose
    /// choice is told to nobody (`replace::effects_chosen`).
    Effects(Vec<Option<(ChoiceMade, Option<u32>)>>),
    Events(Vec<ReplacementOccurrence>),
    /// Things all players can see, put on the top or the bottom of a library: which end each goes to, in the order they were
    /// offered, so that nothing says the order they are put there in (CR 401.4).
    LibraryEnds(Vec<ObjectId>),
}

/// Every answer the question of a choice made in secret takes: one option, one player, one card. No printed choice that is made
/// in secret and then revealed asks anything else but a number (Wheel of Misfortune), which has too many: those listed are the
/// ones that differ in what they do, from the least to the highest life total in the game, 255 of them at most. They are what a
/// search's world guesses another seat's answer from (`worlds::determinize`) and nothing else: the answer itself is any the
/// question takes, and what is listed says nothing of it. A question not listed here would leave a world the real answer, as one
/// alone does: whether a voter casts a vote they may cast (`PlayRule::AdditionalVotes`), for another answer would leave the votes
/// after it to other questions. What each vote is for is guessed; how many there are is not. The rules don't say whether a player
/// makes that number known as they vote or as the votes are revealed (CR 101.4b, 701.38d).
fn possible_answers(state: &GameState, kind: &RequestKind) -> Vec<Answer> {
    match kind {
        RequestKind::ChooseNumber { least, most, .. } => {
            let life = state.apnap().map(|p| state.player(p).life.max(0) as u32).max().unwrap_or(0);
            let last = life.clamp(*least, *most).min(least + 254);
            (*least..=last).map(Answer::Announce).collect()
        }
        RequestKind::ChooseModes { eligible, count: 1, .. } => eligible.iter().map(|&i| Answer::Modes(vec![i])).collect(),
        RequestKind::ChoosePlayer { candidates, .. } => candidates.iter().map(|&p| Answer::Player(p)).collect(),
        RequestKind::ChooseCards { cards, rule, .. } => rule.among.as_ref().unwrap_or(cards).iter().map(|&card| Answer::Cards(vec![card])).collect(),
        RequestKind::May { .. } => Vec::new(),
        other => {
            debug_assert!(false, "a question asked in secret whose answers are not listed: {other:?}");
            Vec::new()
        }
    }
}

pub(crate) fn publishes(state: &GameState, kind: &RequestKind) -> Option<Publishes> {
    let hidden = |id: ObjectId| id.index() < state.objects.len() && state.obj(id).zone.kind().is_hidden();
    let (source, to, shape) = match kind {
        RequestKind::ChooseCards { source, purpose, .. } | RequestKind::ChooseTarget { source, purpose, .. } => {
            (*source, ChosenTo::of(*purpose), Shape::Objects)
        }
        // A search's cards found (CR 701.23): "each player searches ... then puts them onto the battlefield" has each find
        // theirs in turn before they enter together (Field of Ruin). A card found in a library is one the other seats may
        // not look at: they are told a card was found, or none.
        RequestKind::SearchLibrary { source, destination, .. } => {
            let to = match destination {
                SearchDestination::Hand => ChosenTo::PutIntoHand,
                SearchDestination::TopOfLibrary => ChosenTo::PutOnTop,
                SearchDestination::Graveyard => ChosenTo::PutIntoGraveyard,
                SearchDestination::Battlefield | SearchDestination::BattlefieldTapped => ChosenTo::PutOntoBattlefield,
                SearchDestination::Exile | SearchDestination::ExileFaceDown => ChosenTo::Exile,
                SearchDestination::Cast | SearchDestination::CastFree | SearchDestination::Found | SearchDestination::LandTappedElseHand => ChosenTo::Choose,
            };
            (*source, to, Shape::Objects)
        }
        RequestKind::ChoosePlayer { source, .. } => (*source, ChosenTo::Choose, Shape::Objects),
        RequestKind::ChooseNumber { source, .. } => (*source, ChosenTo::Choose, Shape::Number),
        RequestKind::ChooseColors { source, .. } | RequestKind::ChooseName { source, .. } | RequestKind::ChooseSubtype { source, .. } => {
            (*source, ChosenTo::Choose, Shape::Quality)
        }
        RequestKind::DistributeCards { source, cards, destinations, .. }
            if matches!(destinations.as_slice(), [top, bottom] if top.kind == DestinationKind::LibraryTop && bottom.kind == DestinationKind::LibraryBottom)
                && !cards.iter().any(|&card| hidden(card)) =>
        {
            (*source, ChosenTo::Choose, Shape::LibraryEnds(cards.clone()))
        }
        RequestKind::OrderReplacementOccurrences { occurrences } => (ObjectId::NONE, ChosenTo::ApplyFirst, Shape::Events(occurrences.clone())),
        RequestKind::May { source, purpose } => {
            let about = match *purpose {
                Purpose::AskMove(_, object) => Target::Object(object),
                Purpose::AskDamage(_, damage) => damage.to,
                _ => Target::None,
            };
            let tells = match about {
                Target::Object(object) => hidden(object),
                // As a card enters (`GameState::moving_together`): it is put there whatever is answered.
                _ => hidden(*source) && !state.moving_together.borrow().contains(source),
            };
            if tells || matches!(purpose, Purpose::RevealForMiracle(_)) {
                return None;
            }
            (*source, ChosenTo::Choose, Shape::May(about))
        }
        RequestKind::ChooseModes { source, modes, .. } => {
            let labels: Vec<Option<ChoiceMade>> = modes
                .iter()
                .map(|label| match *label {
                    Label::Card(card, i) | Label::Option(card, i) => Some(ChoiceMade::Option(card, i, WordsKey::PRINTED)),
                    Label::WordedCard(card, i, words) | Label::WordedOption(card, i, words) => Some(ChoiceMade::Option(card, i, words.key())),
                    Label::Name(card) => Some(ChoiceMade::Name(card)),
                    _ => None,
                })
                .collect();
            if labels.iter().all(Option::is_none) {
                return None;
            }
            (*source, ChosenTo::Choose, Shape::Options(labels))
        }
        _ => return None,
    };
    Some(Publishes { source, to, shape })
}

impl<'a> Cx<'a> {
    pub fn s(&self) -> &GameState {
        &self.g.state
    }

    pub fn st(&mut self) -> &mut GameState {
        &mut self.g.state
    }

    pub fn cards(&self) -> &'static CardTable {
        self.g.cards
    }

    /// How the source of the spell or ability resolving now acquired that ability (CR 607.5), where `source` is that source:
    /// what a delayed or reflexive triggered ability it creates is linked by. Own for anything else.
    pub(crate) fn resolving_acquired(&self, source: ObjectId) -> Acquired {
        let s = &self.g.state;
        let serial = s.agenda.iter().rev().find_map(|f| match f.kind {
            cantrip_state::FrameKind::Resolve { serial } => Some(serial),
            _ => None,
        });
        serial
            .and_then(|serial| s.stack.iter().find(|i| i.serial == serial))
            .filter(|i| i.object == source)
            .map_or(Acquired::OWN, |i| i.acquired)
    }

    /// A player who conceded by this point of the run leaves the game here, on every replay (`Game::concede`). Again at the
    /// same point does nothing more: a player who has left does not leave again - but one whose leaving was undone with the
    /// action it came in the middle of (`takeback::take_back`) does. What a leaving brings about - the return of what was exiled
    /// until a permanent leaves - ends events of the run (`Cx::one_event`), and who concedes after those leaves here too.
    pub(crate) fn concessions_here(&mut self) -> bool {
        if self.g.state.agenda.get(self.frame).is_none_or(|f| f.conceded.is_empty()) {
            return false;
        }
        let mut changed = false;
        while !self.g.state.is_over() {
            let conceding = self.conceding_here().next();
            let Some(player) = conceding else { break };
            // They leave at the question they conceded at, which what was chosen before it was told ahead of (`tell_waiting`): the
            // history up to there is what it was, however often the run is redone.
            for chose in std::mem::take(&mut self.g.choices_waiting) {
                self.record_only(chose);
            }
            takeback::leave(self, player);
            changed = true;
        }
        changed
    }

    /// The players who conceded by this point of the run and are still in the game: whom `concessions_here` has leave it.
    pub(crate) fn conceding_here(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.g.state.agenda.get(self.frame).map_or(&[][..], |f| &*f.conceded).iter()
            .filter(|&&(at, events, p)| at as usize <= self.cursor && events <= self.g.one_event.count && !self.g.state.player(p).lost)
            .map(|&(_, _, p)| p)
    }

    /// Carries out `f`, which works out what is to happen at one time and then makes it happen (`event_happens`), every question
    /// it asks before that included - which of several replacement effects applies first, what is paid as a permanent enters.
    /// All of it is judged on one game: the one before the event (CR 603.10a, 614.12, 616.1, 704.3). So a player who
    /// concedes at one of those questions (CR 104.3a) leaves before the event, of which nothing has happened yet, and it is worked
    /// out again without them and what left with them (CR 800.4a): what moves, what applies to it and who chooses that, what
    /// looks back on it. What was answered for it is asked again. One within the working out of another is a part of that one.
    pub(crate) fn one_event<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        if self.g.one_event.began.is_some() {
            return f(self);
        }
        self.g.one_event.count += 1;
        // What a leaving does is an event of its own, at whose questions another player may concede.
        while self.concessions_here() {
            self.g.one_event.count += 1;
        }
        self.g.one_event.began = Some((self.cursor as u32, self.g.one_event.count));
        if !self.g.at_once {
            self.g.choices_waiting.clear();
        }
        self.g.one_event.log = self.g.log.len();
        let result = f(self);
        self.event_happens();
        result
    }

    /// Carries out `f`, which works out a part of the event under way: an event within it is no end of that one
    /// (`OneEvent::planning`).
    pub(crate) fn working_out<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.g.one_event.planning += 1;
        let result = f(self);
        self.g.one_event.planning -= 1;
        result
    }

    /// What `one_event` worked out is worked out, and happens now: who concedes at a question from here on leaves after it.
    pub(crate) fn event_happens(&mut self) {
        let event = &mut self.g.one_event;
        if event.planning == 0 && event.began.take().is_some() {
            event.count += 1;
            if !self.g.at_once {
                self.g.choices_waiting.clear();
            }
        }
    }

    /// Carries out `f`, which asks players in turn about things that will happen at one time, each question's concession coming
    /// where it is asked, unlike `one_event`'s: each player asked knows what the ones before them chose (CR 101.4b,
    /// `tell_waiting`).
    pub(crate) fn at_once<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        if self.g.at_once || self.g.one_event.began.is_some() {
            return f(self);
        }
        self.g.at_once = true;
        let result = f(self);
        self.g.at_once = false;
        self.g.choices_waiting.clear();
        result
    }

    /// Stops a cast (`Game::casting`) that a player leaving the game (CR 104.3a) has ended. Where its caster left, the spell left
    /// with them or was exiled (CR 800.4a), so nobody goes on announcing or paying for it, and what they did stands: it stops
    /// with no question waiting, which only `cast::cast_as_it_resolves` sees, and the resolution goes on from there (one who
    /// leaves as they cast with priority ends their action whole, `Game::concede`). Where the spell left with its owner, its
    /// caster can't complete the cast, and it is taken back as any other that can't be (CR 601.2, 734.1).
    pub(crate) fn still_casting(&self) -> R<()> {
        match self.g.casting {
            Some(Casting { player, .. }) if !self.g.state.in_game(player) => Err(Stop::Suspend),
            Some(Casting { spell, .. }) if cantrip_state::departed(&self.g.state, spell) => Err(Stop::Cancel),
            _ => Ok(()),
        }
    }

    /// Whether the question this run puts `player` next is one answered before, which `ask_core` gives back whatever the question
    /// lists: a run is redone from its start once its question is answered (`Game::answer`), so what it works out to ask was
    /// worked out for the answer already, and checked against it then (`validate::check`). Not where a player conceded in the
    /// run, whose question is worked out again without them, nor in a required cast's search, which narrows what is asked.
    pub(crate) fn answered_before(&self, player: PlayerId) -> bool {
        let frame = &self.g.state.agenda[self.frame];
        frame.conceded.is_empty()
            && !self.g.state.player(player).lost
            && !required::searching(self.g, self.frame)
            && frame.answers.get(self.cursor).is_some_and(|&(by, _)| by.is_none_or(|by| by == player))
    }

    /// A question a rule procedure asks a player about their own game action - priority, attacks, blocks, the discard to hand
    /// size, a mulligan, the order of their triggers, a choice of the rules about their own objects: None when the player has
    /// left the game, whether before or as it is asked (a concession at this point of the run), for the action ends with them
    /// and no one makes it (CR 800.4a, 800.4d, 800.4j). The procedure goes on as the player's leaving requires.
    pub(crate) fn ask_rule(&mut self, player: PlayerId, kind: RequestKind) -> R<Option<Answer>> {
        self.concessions_here();
        if self.g.state.player(player).lost {
            return Ok(None);
        }
        self.ask_told(player, kind).map(Some)
    }

    /// `ask_core` for a procedure whose question follows from more than what it lists - what is on the stack, what each of several
    /// answers would leave legal: none, and the question not put, where a player leaves the game as it would be, or as it is asked
    /// who makes it for one who has left (CR 104.3a, 800.4g-h). The procedure then reads the game again and asks anew.
    pub(crate) fn ask_anew(&mut self, player: PlayerId, kind: RequestKind, may_cancel: bool) -> R<Option<Answer>> {
        self.g.asking_anew = Some(false);
        let answer = self.ask_core(player, kind, may_cancel);
        let left = self.g.asking_anew.take();
        answer.map(|answer| (left != Some(true)).then_some(answer))
    }

    /// `ask_anew` for a question of a payment (CR 601.2g-h): what it offers is worked out again where another player leaves the
    /// game as it is asked, who may leave the payer with more to pay with (what comes back as a permanent of theirs leaves), not
    /// only with less (CR 800.4a). A payer who leaves pays nothing (CR 800.4f).
    pub(crate) fn ask_paying(&mut self, payer: PlayerId, kind: RequestKind, may_cancel: bool) -> R<Option<Answer>> {
        let answer = self.ask_anew(payer, kind, may_cancel)?;
        Ok(answer.or_else(|| (!self.g.state.in_game(payer)).then_some(Answer::Pass)))
    }

    /// How much of the history the question this run is about to put leaves beyond any answer, cancel or take-back to cut
    /// back (`Frame::log_kept`): an action being taken may be given up whole (CR 734.1, `Game::run`), from its frame's start;
    /// any other run only from the start of an action still under way within it (`takeback::kept_to`), or of an event being
    /// worked out, which a concession has worked out again (`one_event`).
    fn log_kept(&self) -> u32 {
        let frame = &self.g.state.agenda[self.frame];
        let kept = match frame.kind {
            FrameKind::Act { .. } => frame.log_mark,
            _ => takeback::kept_to(self.g) as u32,
        };
        let event = &self.g.one_event;
        if event.began.is_some() { kept.min(event.log as u32) } else { kept }
    }

    pub fn ask_core(&mut self, player: PlayerId, kind: RequestKind, may_cancel: bool) -> R<Answer> {
        self.ask_core_in(player, kind, may_cancel, None)
    }

    /// `ask_core` for a question whose asking text has `text` for words rather than its source's (`Request::words`): a
    /// reflexive or delayed triggered ability's targets, chosen in the words of the text that made it (CR 603.12, 113.7a).
    pub(crate) fn ask_core_in(&mut self, player: PlayerId, kind: RequestKind, may_cancel: bool, text: Option<Words>) -> R<Answer> {
        // A question of a required cast's (`required`): asked without its dead answers, and a dead end where every answer is.
        if required::searching(self.g, self.frame) {
            return self.ask_core_required(player, kind, may_cancel, text);
        }
        self.ask_core_free(player, kind, may_cancel, text)
    }

    /// `ask_core` for a question of a required cast's (`required`), off the ordinary path.
    #[cold]
    #[inline(never)]
    fn ask_core_required(&mut self, player: PlayerId, kind: RequestKind, may_cancel: bool, text: Option<Words>) -> R<Answer> {
        let words = self.asking_words(&kind, text);
        let Ok(kind) = required::narrow(self.g, self.frame, player, kind, words) else { return Err(Stop::Cancel) };
        let shape = kind.clone();
        let answer = self.ask_core_free(player, kind, may_cancel, text)?;
        required::walked(self.g, self.frame, &shape, &answer);
        Ok(answer)
    }

    /// `ask_core` without a required cast's narrowing: its body, in `ask_core` itself on the ordinary path.
    #[inline(always)]
    fn ask_core_free(&mut self, player: PlayerId, kind: RequestKind, may_cancel: bool, text: Option<Words>) -> R<Answer> {
        // An action whose payment has made hidden information known may not be taken back (`takeback::may_take_back`, CR
        // 734.1): its player is offered no cancel.
        let announced = may_cancel;
        let may_cancel = may_cancel && takeback::may_take_back(self.g);
        // A real choice, asked or answered on a re-run, ends a run of passes (`loops`; RX-4).
        // A player who conceded at this point of the run leaves the game here, on every replay (`Game::concede`).
        let any_conceded = !self.g.state.agenda[self.frame].conceded.is_empty();
        // Only at a question that is put to a player still in the game: one to a player who had already left is answered for
        // them or asked of another (below), and a concession comes no earlier than the question it was made at.
        let left = !self.g.state.player(player).lost && self.concessions_here();
        // A cast whose player has just left goes no further, whoever is asked (CR 800.4a).
        self.still_casting()?;
        if left && self.g.asking_anew.is_some() {
            self.g.asking_anew = Some(true);
            return Ok(Answer::Pass);
        }
        // A player who has left the game makes no choice: a cost is not paid, and anything else is chosen by another player
        // (CR 800.4f-h). Any question this asks is one of the run's, replayed as the others are.
        if self.g.state.player(player).lost {
            // But a player who concedes as an "each player" step that reached them, still in the game, asks them is no longer one
            // of "each player" (CR 800.4a, `cantrip_mechanics::players`): no one is asked in their place.
            if self.reached == Some(player) {
                return Ok(Answer::Pass);
            }
            return match cantrip_state::stand_in(&self.g.state, &kind, player) {
                // No one is asked: a procedure that can tell asks through `ask_rule`.
                cantrip_state::StandIn::Unpaid | cantrip_state::StandIn::NotAsked => Ok(Answer::Pass),
                // Nor where all there was to choose among left with them, so that nobody picks who makes a choice there isn't.
                _ if let Err(answer) = cantrip_state::without_departed(&self.g.state, kind.clone(), may_cancel) => Ok(answer),
                cantrip_state::StandIn::By(other) => self.ask_core_in(other, kind, may_cancel, text),
                cantrip_state::StandIn::Chosen { chooser, source, candidates } => {
                    // A player who leaves as this is asked: who chooses, and who may be chosen, is worked out again without them.
                    if self.concessions_here() {
                        if self.g.asking_anew.is_some() {
                            self.g.asking_anew = Some(true);
                            return Ok(Answer::Pass);
                        }
                        return self.ask_core_in(player, kind, may_cancel, text);
                    }
                    let chosen = self.choose_stand_in(chooser, source, candidates, may_cancel)?;
                    self.ask_core_in(chosen, kind, may_cancel, text)
                }
            };
        }
        // After a concession here or earlier in the run, the question offers nothing that left with the player who conceded
        // (CR 800.4a): the code asking it listed what it offers before they left. A question left with nothing to ask is answered
        // unasked. What `as_allowed` let be asked stays allowed: a player leaving only takes away what kept a card from being
        // discarded or sacrificed, and ends no effect that gave the player asked control (CR 800.4a).
        let changed = any_conceded && self.g.state.agenda[self.frame].conceded.iter().any(|&(at, _, _)| at as usize <= self.cursor);
        let kind = if changed {
            match self.without_departed(player, kind, announced) {
                Ok(kind) => kind,
                Err(answer) => return Ok(answer),
            }
        } else {
            kind
        };
        // The answer given here before, replayed: only ever the answer of the player asked, and after a concession earlier in the
        // run only one that still answers the question (the game may have changed under it).
        let replay = {
            let frame = &self.g.state.agenda[self.frame];
            frame
                .answers
                .get(self.cursor)
                .filter(|(by, _)| by.is_none_or(|by| by == player))
                .map(|(_, answer)| answer)
                .filter(|answer| !changed || validate::check(&*self.g, &Request { id: 0, player, kind: kind.clone(), may_cancel, words: self.asking_words(&kind, text) }, answer).is_ok())
                .cloned()
        };
        if replay.is_none() && self.cursor < self.g.state.agenda[self.frame].answers.len() {
            let (at, cursor) = (self.frame, self.cursor);
            self.g.state.update_frame(at, |f| {
                f.answers.truncate(cursor);
            });
        }
        if !self.g.choices_waiting.is_empty() {
            self.tell_waiting(player);
        }
        loops::asked(&mut self.g.state, &kind);
        if let Some(answer) = replay {
            self.cursor += 1;
            if Self::shows(&kind) {
                self.shown(player, &kind);
            }
            return Ok(answer);
        }
        let frame = &self.g.state.agenda[self.frame];
        // A question is already waiting: an operation that cannot carry the suspension out (a zone change asking
        // which replacement applies first) went on with the first, and the run is abandoned and replayed once the
        // answer is in (see `Game::run`). No second question replaces it.
        if frame.pending.is_some() {
            return Err(Stop::Suspend);
        }
        settle::verify_control(self);
        let words = self.asking_words(&kind, text);
        let id = self.g.state.request_id();
        let at = self.frame;
        let kept = self.log_kept();
        let event = self.g.one_event;
        let leave_at = event.began.unwrap_or((self.cursor as u32, event.count));
        let secret = self.g.choices_announced.as_ref().map(|t| t.secret.clone().into()).unwrap_or_default();
        self.g.state.update_frame(at, |f| {
            f.pending = Some(Request { id, player, kind, may_cancel, words });
            f.log_kept = kept;
            f.leave_at = leave_at;
            f.secret = secret;
        });
        // The position the question is asked in: a run that goes on past it is wound back to here (`Game::run`).
        self.asked_at = Some((self.g.state.mark(), self.g.log.len()));
        Err(Stop::Suspend)
    }

    /// Puts the question a run written in stages goes on with at stage `next` once it is answered (`Game::ask_then`). Of a player
    /// who has left the game (CR 800.4f-h), as `ask_core` treats it: a cost is not paid - the run goes on at the next stage with
    /// nothing given - and anything else is asked of the player who makes it instead, once that player has been chosen where
    /// there is a choice.
    fn ask_staged(&mut self, next: u16, player: PlayerId, kind: RequestKind, words: Option<Box<Words>>) {
        let at = self.frame;
        let stands_in = (!self.g.state.in_game(player)).then(|| cantrip_state::stand_in(&self.g.state, &kind, player));
        if matches!(stands_in, Some(cantrip_state::StandIn::By(_) | cantrip_state::StandIn::Chosen { .. }))
            && let Err(answer) = cantrip_state::without_departed(&self.g.state, kind.clone(), false)
        {
            return self.staged_unasked(next, answer);
        }
        let (player, kind, words, waiting) = match stands_in {
            None => (player, kind, words, None),
            Some(cantrip_state::StandIn::By(other)) => (other, kind, words, None),
            Some(cantrip_state::StandIn::Chosen { chooser, source, candidates }) => (chooser, who_makes_it(source, candidates), None, Some(Box::new((next, kind, words)))),
            Some(cantrip_state::StandIn::Unpaid | cantrip_state::StandIn::NotAsked) => return self.staged_unasked(next, Answer::Pass),
        };
        settle::verify_control(self);
        loops::asked(&mut self.g.state, &kind);
        let id = self.g.state.request_id();
        let kept = self.log_kept();
        self.g.state.update_frame(at, |f| {
            f.staged = true;
            f.next_stage = next;
            f.stand_in = waiting;
            f.pending = Some(Request { id, player, kind, may_cancel: false, words });
            f.log_kept = kept;
        });
    }

    /// A run written in stages goes on at stage `next` with an answer nobody was asked for.
    fn staged_unasked(&mut self, next: u16, answer: Answer) {
        let at = self.frame;
        self.g.state.update_frame(at, |f| {
            f.staged = true;
            f.stand_in = None;
            f.pending = None;
            f.answers = vec![(None, answer)];
            f.stage = next;
        });
    }

    /// Which of `candidates` makes a choice a player who left the game was to make, as `chooser` chooses (CR 800.4g-h,
    /// `cantrip_state::StandIn::Chosen`).
    fn choose_stand_in(&mut self, chooser: PlayerId, source: ObjectId, candidates: Vec<PlayerId>, may_cancel: bool) -> R<PlayerId> {
        let first = candidates[0];
        match self.ask_core(chooser, who_makes_it(source, candidates), may_cancel)? {
            Answer::Player(p) => Ok(p),
            _ => Ok(first),
        }
    }

    /// Who makes a choice an object of `controller`'s gives `player`, asked as the rules put that object on the stack: `player`,
    /// or once they have left the game whoever makes it instead (CR 800.4g, `cantrip_state::another_chooser`). None where a player
    /// leaves the game as that is asked (CR 104.3a): what there is to choose is read again first.
    pub(crate) fn who_chooses(&mut self, player: PlayerId, controller: PlayerId, source: ObjectId) -> R<Option<PlayerId>> {
        if self.g.state.in_game(player) {
            return Ok(Some(player));
        }
        Ok(match cantrip_state::another_chooser(&self.g.state, source, controller) {
            cantrip_state::StandIn::By(other) => Some(other),
            cantrip_state::StandIn::Chosen { .. } if self.concessions_here() => None,
            cantrip_state::StandIn::Chosen { chooser, source, candidates } => Some(self.choose_stand_in(chooser, source, candidates, false)?),
            cantrip_state::StandIn::Unpaid | cantrip_state::StandIn::NotAsked => Some(controller),
        })
    }

    /// Whether nothing this run does from here on can matter: it has put a question to a player that it could not stop at
    /// (`asked_at`: which replacement effect applies first, a "you may ... instead") and goes on only with a default answer
    /// no one gave, to be wound back to where the question was asked once it ends (`Game::run`) and run again with the
    /// answer. Every way that run can end is that: one that returns with the question waiting, or stops at a later
    /// question, which finds it waiting. So the work it would do is thrown away whatever it is - the 2^K draws K "draw two
    /// cards instead" make of one (#3451) - and is not done.
    ///
    /// Only where nothing can keep that work or wind the run back past its question instead: in a frame not written in
    /// stages (a staged run that stops keeps what it did, `ask_then`), not an announcement (one given up is taken back to
    /// where it began, `Stop::Cancel`), with no action under way that began before the question (a cast or payment an
    /// effect makes, a mana ability activated for one, a declaration with costs: a take-back winds it back to its start,
    /// before the question, `takeback::none_under_way_since_before`), and outside a hypothetical game whose chance is
    /// enumerated (a speculation or a judge of mana counts the chance operations its runs meet).
    #[inline]
    pub(crate) fn past_its_question(&self) -> bool {
        match self.asked_at {
            None => false,
            Some((asked, _)) => self.question_waits_unkept(asked),
        }
    }

    #[cold]
    #[inline(never)]
    fn question_waits_unkept(&self, asked: Mark) -> bool {
        let Some(frame) = self.g.state.agenda.get(self.frame) else { return false };
        frame.pending.is_some()
            && !frame.staged
            && !matches!(frame.kind, FrameKind::Act { .. })
            && self.g.hypothetical_chance.is_none()
            && takeback::none_under_way_since_before(self.g, asked)
    }

    /// `cantrip_state::without_departed`, with a choice of exactly so many cards judged by the rest of its rule too: where no
    /// such choice is left among the cards there are ("a land card that player owns", that player gone), a cost is given up (CR
    /// 118.3), what is done as far as it can be takes as many as it can (`Selection::or_fewer`, CR 609.3), and where that is
    /// none, or it is done whole or not at all, it is answered with none, unasked.
    #[cold]
    fn without_departed(&self, player: PlayerId, kind: RequestKind, may_cancel: bool) -> Result<RequestKind, Answer> {
        let mut kind = cantrip_state::without_departed(&self.g.state, kind, may_cancel)?;
        let search = matches!(kind, RequestKind::SearchLibrary { .. });
        if let RequestKind::ChooseCards { source, cards, rule, .. } | RequestKind::SearchLibrary { source, library: cards, rule, .. } = &mut kind
            && let Count::Exactly(n) = rule.count
            && !cantrip_api::select::can_answer(self, rule, player, *source, cards)
        {
            if may_cancel {
                return Err(Answer::Cancel);
            }
            rule.count = Count::AsManyAsCan(n);
            let none = cantrip_api::select::Choice { chooser: player, source: *source, candidates: cards, selected: &[] };
            if !search && !rule.or_fewer || !cantrip_api::select::judge(self, rule, &none).addable.any() {
                return Err(Answer::Cards(Vec::new()));
            }
        }
        Ok(kind)
    }

    /// Whether a question shows its player the cards it names (`shown`).
    fn shows(kind: &RequestKind) -> bool {
        matches!(
            kind,
            RequestKind::DistributeCards { .. } | RequestKind::SearchLibrary { .. } | RequestKind::ChooseCards { .. } | RequestKind::ChooseName { .. } | RequestKind::ChooseTarget { .. }
        )
    }

    /// The hidden cards a question showed its player, recorded as it is answered (`Event::Shown`): the cards a scry,
    /// surveil or look at the top looked at, a library searched, a hand chosen from. Only the questions that show cards;
    /// priority and combat name nothing hidden.
    #[inline(never)]
    fn shown(&mut self, player: PlayerId, kind: &RequestKind) {
        let mut hidden: Vec<ObjectId> = Vec::new();
        kind.objects(&mut |id| {
            if id.index() < self.g.state.objects.len() && !hidden.contains(&id) && hidden_from(&self.g.state, player, id) {
                hidden.push(id);
            }
        });
        for card in hidden {
            self.record(Event::Shown { player, card });
        }
    }

    /// Whether a choice asked now is published (`Event::Chose`, CR 101.4b): one an effect asks as a spell or ability resolves
    /// (CR 608.2d) of several players in turn before acting on their choices together (CR 101.4: inside
    /// `Game::choosing_in_turn`, announced), or one asked for an event before it happens (`for_an_event`); outside a mana
    /// ability's (whose choices are its own). One asked of a player who has left the game is too, as the choice of the player who
    /// makes it (CR 800.4g, `ask_publishing`).
    pub(crate) fn publishes_choices(&self) -> bool {
        (match self.telling() {
            Some(told) => told != ChoicesTold::Never && self.g.state.agenda.get(self.frame).is_some_and(|f| matches!(f.kind, FrameKind::Resolve { .. })),
            None => self.for_an_event(),
        }) && self.mana_source.is_none()
    }

    /// How what is asked now is told, inside `Game::choosing_in_turn`. An event that happens among choices made in secret - what a
    /// player leaving the game brings about (CR 800.4a) - is none of them: what it asks is told as any event's questions are.
    fn telling(&self) -> Option<ChoicesTold> {
        self.g.choices_announced.as_ref().map(|t| t.told).filter(|&told| told != ChoicesTold::Together || !self.for_an_event())
    }

    /// Whether what is asked now is asked for an event before any of it happens (`one_event`, `at_once`).
    fn for_an_event(&self) -> bool {
        self.g.one_event.began.is_some() || self.g.at_once
    }

    /// `ask_core`, the choice published where the players asked after this one are to know it (CR 101.4b,
    /// `publishes_choices`): every question a card asks, and every one the rules ask for what several players' things do at
    /// one time. Only an answer the player gave (the cursor moves past it), not one the rules gave for them.
    pub(crate) fn ask_told(&mut self, player: PlayerId, kind: RequestKind) -> R<Answer> {
        let publishes = if self.publishes_choices() { publishes(&self.g.state, &kind) } else { None };
        self.ask_publishing(player, kind, publishes)
    }

    /// `ask_told` of a question published as `publishes` says: as the choice of the player who made it, who is another than
    /// `player` once `player` has left the game (CR 800.4g).
    pub(crate) fn ask_publishing(&mut self, player: PlayerId, kind: RequestKind, publishes: Option<Publishes>) -> R<Answer> {
        let before = self.cursor;
        let possible = (self.telling() == Some(ChoicesTold::Together)).then(|| possible_answers(&self.g.state, &kind));
        let answer = self.ask_core(player, kind, false)?;
        if self.cursor == before {
            return Ok(answer);
        }
        let at = self.cursor - 1;
        let player = self.g.state.agenda[self.frame].answers[at].0.unwrap_or(player);
        if let Some(possible) = possible
            && let Some(telling) = &mut self.g.choices_announced
        {
            telling.secret.push(SecretChoice { at: at as u32, player, possible });
        }
        if let Some(publishes) = publishes {
            self.publish_choice(player, &publishes, &answer);
        }
        Ok(answer)
    }

    /// Tells every player the choice `chose` is (`Event::Chose`): at once inside `Game::choosing_in_turn`, or once its steps are
    /// done for choices made in secret, else as another player is about to choose for the same event (`tell_waiting`).
    pub(crate) fn tell_choice(&mut self, chose: Event) {
        match self.telling() {
            None => return self.g.choices_waiting.push(chose),
            Some(ChoicesTold::Together) => return self.g.choices_announced.as_mut().expect("being told").kept.push(chose),
            Some(_) => {}
        }
        for waiting in std::mem::take(&mut self.g.choices_waiting) {
            self.record_only(waiting);
        }
        self.record_only(chose);
    }

    /// `player` is about to be asked something: what other players chose for the event being worked out is known to them first
    /// (CR 101.4b). Nothing of what they chose themselves alone, which nobody else is choosing after.
    #[cold]
    fn tell_waiting(&mut self, player: PlayerId) {
        if self.g.choices_waiting.iter().any(|chose| chose.player() != Some(player)) {
            for chose in std::mem::take(&mut self.g.choices_waiting) {
                self.record_only(chose);
            }
        }
    }

    /// A choice `player` made, told so that every player choosing after them knows it (`tell_choice`, CR 101.4b): what `answer`
    /// chose of the question `publishes` was read from. Recorded only: nothing triggers on it, and it changes nothing.
    #[inline(never)]
    fn publish_choice(&mut self, player: PlayerId, publishes: &Publishes, answer: &Answer) {
        let (source, to) = (publishes.source, publishes.to);
        let chose = |cx: &mut Self, choice: ChoiceMade| cx.tell_choice(Event::Chose { player, source, choice, to });
        match (&publishes.shape, answer) {
            (Shape::Objects, Answer::Cards(cards)) => {
                for &card in cards {
                    chose(self, ChoiceMade::Object(card));
                }
            }
            (Shape::Objects, Answer::Targets(targets)) => {
                for &target in targets {
                    match target {
                        Target::Object(object) => chose(self, ChoiceMade::Object(object)),
                        Target::Player(p) => chose(self, ChoiceMade::Player(p)),
                        Target::Ability(_) | Target::None => {}
                    }
                }
            }
            (Shape::Objects, Answer::Player(p)) => chose(self, ChoiceMade::Player(*p)),
            (Shape::Options(labels), Answer::Modes(indices)) => {
                for &i in indices {
                    // In the words the player was asked it in (CR 612.1), kept in the record as they were then: every
                    // player is told the same, now and on every replay.
                    if let Some(&Some(option)) = labels.get(usize::from(i)) {
                        chose(self, option);
                    }
                }
            }
            (Shape::Number, Answer::Announce(n)) => chose(self, ChoiceMade::Number(*n)),
            (Shape::May(about), Answer::Yes | Answer::No) => chose(self, ChoiceMade::May(*answer == Answer::Yes, *about)),
            (Shape::Quality, Answer::Colors(colors)) => {
                for &color in colors {
                    chose(self, ChoiceMade::Color(color));
                }
            }
            (Shape::Quality, Answer::Name(Some(card))) => chose(self, ChoiceMade::Name(*card)),
            (Shape::Quality, Answer::Subtype(subtype)) => chose(self, ChoiceMade::Subtype(*subtype)),
            (Shape::Effects(effects), Answer::Index(i)) => {
                if let Some(&Some((effect, value))) = effects.get(usize::from(*i)) {
                    chose(self, effect);
                    if let Some(n) = value {
                        chose(self, ChoiceMade::Number(n));
                    }
                }
            }
            (Shape::LibraryEnds(cards), Answer::Placements { placements, .. }) => {
                for &card in cards {
                    let to = if placements[0].contains(&card) { ChosenTo::PutOnTop } else { ChosenTo::PutOnBottom };
                    self.tell_choice(Event::Chose { player, source, choice: ChoiceMade::Object(card), to });
                }
            }
            (Shape::Events(events), Answer::CostPayment(i)) => {
                if let Some(event) = events.get(*i) {
                    chose(self, match *event {
                        ReplacementOccurrence::Life { amount, .. } => ChoiceMade::Life(amount),
                        ReplacementOccurrence::Object { object, .. } => ChoiceMade::Object(object),
                    });
                }
            }
            _ => {}
        }
        // A choice of objects that chose none ("you may put a card from your hand onto the battlefield", answered with
        // nothing) is a choice too: the players after know it was nothing.
        let none = match answer {
            Answer::Cards(cards) => cards.is_empty(),
            Answer::Targets(targets) => targets.is_empty(),
            Answer::Pass => true,
            _ => false,
        };
        if matches!(publishes.shape, Shape::Objects) && none {
            chose(self, ChoiceMade::Nothing);
        }
    }

    /// A delayed triggered ability is created (CR 603.7) about `subject`, carrying `chosen` (`Delayed::chosen`).
    fn delayed(&mut self, when: DelayedWhen, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target, chosen: Option<ChosenValue>) {
        let since = self.g.log.len() as u32;
        let acquired = self.resolving_acquired(source);
        let words = Some(Query::words(&*self, source));
        self.g.state.delayed_push(cantrip_state::Delayed { when, source, controller, ability, subject, members: cantrip_state::Span::default(), since, acquired, words, unless: None, chosen });
    }

    /// A reflexive triggered ability triggers (CR 603.12): `count` is the number its "that many" counts, if it has one, which the
    /// filter of its targets reads too (`Query::event_data`).
    fn reflexive(&mut self, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target, count: Option<u32>, objects: &[ObjectId]) {
        // A reflexive triggered ability is an ordinary one (CR 603.12): its intervening "if" must hold for it to trigger at all
        // (CR 603.4), not only as it resolves.
        // Asked as the ability it is, acquired as the resolving one that makes it trigger was (CR 607.5).
        let acquired = self.resolving_acquired(source);
        let by = layers::given_link(self.g.cards, &self.g.state, source, ability, acquired);
        if let AbilityDef::Triggered(TriggeredDef { condition: Some(condition), .. }) = self.g.cards.ability(ability)
            && !condition(&*self, &Asker { asks: Asking::Ability(AbilityInstance::new(ability, acquired)), source, controller, by })
        {
            return;
        }
        let members = self.g.state.members_push(objects);
        self.g.state.trigger_push(cantrip_state::PendingTrigger { chosen: None, cause: None, serial: 0, event_amount: None,
            source,
            ability,
            controller,
            subject,
            data: [count.unwrap_or(0), 0],
            members,
            count,
            since: None,
            acquired,
            instance: acquired,
            // Made to trigger by the resolving ability, it is part of that ability's text, as it was put on the stack
            // (CR 603.12, 113.7a), whatever has changed its source's text since.
            words: Some(Query::words(&*self, source)),
        });
    }

    /// The game state changed with no event to ask the state triggers after (an effect began, an object became a copy): they
    /// are asked now (CR 603.8), or, inside an instruction the card performs as several calls (`Game::one_instruction`), once
    /// it is done - an exchange of control is not judged with one permanent given and the other not yet taken.
    pub(crate) fn state_changed(&mut self) {
        takeback::settled(self, takeback::Rule::Changed, |cx| cx.settle_change());
    }

    fn settle_change(&mut self) {
        library_visibility::sync(self);
        // An attacking or blocking creature that is no longer a creature, and a planeswalker or battle being attacked that is
        // no longer one, leave combat as they stop being one (CR 506.4), not when an event next settles the game; inside an
        // instruction, once it is done (`ops::as_one_instruction`).
        if self.s().settle_held.get() == 0 {
            ops::settle_combat(self);
            // So does a paired creature that is no longer a creature on the battlefield leave its pair (CR 702.95e).
            pairing::settle(self);
            hand_visibility::sync(self);
            world::sync(self);
        }
        given::sync(self);
        let check = &mut self.g.check;
        if check.depth == 0 {
            settle::state_triggers_now(self);
            return;
        }
        check.due = true;
        // A change by an instruction after another's that is not judged yet: the card has not said whether they are one.
        let unsaid = check.done;
        if check.resolving.is_some() && check.depth == 1 {
            check.done = true;
        } else {
            check.open = true;
        }
        if unsaid {
            self.unsaid();
        }
    }

    /// A continuous effect begins (`Game::add_effect`). Its controller is the controller of what made it (CR 611.2a, 113.8,
    /// 603.3a): the replacement effect or mana ability being carried out (`Cx::doer`), else the spell or ability resolving -
    /// whoever controls its source by then (CR 603.7d) - and only for an effect no instruction makes, whoever controls the
    /// source now.
    fn begin_effect(&mut self, source: ObjectId, affected: ObjectId, kind: EffectKind, duration: Duration) {
        // An object that has changed zones is a new object the effect knows nothing of (CR 400.7, 611.2c), and "for as long
        // as [the source] remains on the battlefield" is over before it begins once the source has left (CR 611.2b).
        if !(live(&self.g.state, affected) || kind.outlives(affected)) {
            return;
        }
        // A player who has left the game controls nothing: an effect that would give them control ends as they leave, so one
        // that would begin after they left never does: the object doesn't change to their control (CR 800.4a, 800.4b).
        if let EffectKind::Control(player) = kind
            && self.g.state.player(player).lost
        {
            return;
        }
        // A phased-out permanent is in no set of objects an effect affects, even one naming it (CR 702.26e).
        if self.g.state.obj(affected).zone.is(ZoneKind::PhasedOut) && !kind.outlives(affected) {
            return;
        }
        // CR 113.11: the part of it that would give the object an ability an effect says it can't have doesn't apply to it, now or
        // once that effect has ended; its other parts do.
        let kind = match kind {
            EffectKind::AddKeywords(k) => match Keywords(k.0 & !self.banned_keywords(affected).0) {
                given if given == k => kind,
                Keywords(0) => return,
                given => EffectKind::AddKeywords(given),
            },
            EffectKind::HexproofFrom(_) if self.banned_keywords(affected).has(Keyword::Hexproof) => return,
            other => other,
        };
        // "During its controller's next turn" counts from the turn it begins in, which the core reads, never the card.
        let duration = match duration {
            Duration::DuringControllersNextTurn(_) => {
                debug_assert!(
                    matches!(kind, EffectKind::MustAttackAt(_) | EffectKind::CantAttack),
                    "only the declaration of attackers reads whether it is the controller's next turn"
                );
                Duration::DuringControllersNextTurn(self.g.state.turn.number)
            }
            // Only the untap step reads it, of a permanent's untapping.
            Duration::DuringItsControllersNextUntapStep | Duration::DuringControllersNextUntapSteps(_) => {
                debug_assert!(kind == EffectKind::DoesntUntap, "only an effect on untapping lasts until its controller's next untap step");
                duration
            }
            other => other,
        };
        let controller = self.effect_controller().unwrap_or(self.g.state.obj(source).controller);
        // The changes of layers one instruction makes are made at one time, the timestamp its first took (CR 613.7b,
        // `effect_scope`); the layers apply those from one source on one object as one effect (CR 613.6,
        // `layers::collect_entries`). A replacement or prevention effect, found by its timestamp, has one of its own, as
        // does what a mana ability activated within the instruction makes (`with_mana_interval` begins its own scope).
        // "You may pay [cost] to end this effect" names the effect it is a part of by that timestamp (CR 116.2c).
        let layered = layers::effect_layer(kind).is_some() || matches!(kind, EffectKind::PayToEnd(_));
        let timestamp = match self.g.effect_scope {
            Some(Some(shared)) if layered => shared,
            Some(None) if layered => {
                let first = self.g.state.timestamp();
                self.g.effect_scope = Some(Some(first));
                first
            }
            _ => self.g.state.timestamp(),
        };
        let words = self.granting_words(source, kind);
        let effect = ContinuousEffect { source, controller, timestamp, affected, kind, duration, words };
        // A duration already over as the effect would begin never starts, and the effect does nothing (CR 611.2b).
        if !ops::duration_begins(self, &effect) {
            return;
        }
        self.g.state.effect_push(effect);
        // A static ability given to a permanent that affects other objects makes it a source of static abilities.
        if let EffectKind::AddAbility(ability) = kind
            && matches!(self.cards().ability(ability), AbilityDef::Static(s) if !s.own)
        {
            self.g.state.see_statics();
        }
        // Control is settled as the effect begins; inside an instruction that holds settling (an exchange of control's
        // two halves, CR 701.12a), once it is done (`ops::as_one_instruction`), so what the changes trigger sees them both.
        if matches!(kind, EffectKind::Control(_)) && self.g.state.settle_held.get() == 0 {
            ops::settle_control(self);
        }
        // What it changes may end a "for as long as" (Old Man of the Sea's "that creature's power remains less than or
        // equal to"), and with it the control it gave (CR 611.2b): judged once the instruction is done, since "all creatures
        // get -1/-1" changes them all at one time and no creature's power is compared with one it has not reached yet.
        self.g.check.unsettled = true;
        self.state_changed();
    }

    /// Settles what the effects begun by the instruction that is done, or by the sentence that is, ended (CR 611.2b, 611.2c):
    /// "for as long as" durations and the control they gave, before the state triggers judge it. An event inside the
    /// instruction has settled them as it happened (`ops::settle_at_once`), as it judges the board it finds.
    fn settle_begun(&mut self) {
        if std::mem::take(&mut self.g.check.unsettled) && self.s().settle_held.get() == 0 && ops::settle_lasting_and_control(self) {
            library_visibility::sync(self);
        }
    }

    /// An action the rules make a point of the game is done (a draw, CR 121.2): what it changed with no event is judged now.
    pub(crate) fn judge_if_due(&mut self) {
        if takeback::leaves_again(self.g) {
            return;
        }
        if self.g.check.due {
            settle::state_triggers_now(self);
        } else {
            takeback::nothing_to_judge(self);
        }
    }

    /// The state triggers have judged the game as it is now (`StateCheck`): every change so far is seen.
    pub(crate) fn state_judged(&mut self) {
        let StateCheck { depth, resolving, replacement_callback, unsettled, .. } = self.g.check;
        self.g.check = StateCheck { depth, resolving, replacement_callback, unsettled, judged: true, ..StateCheck::NONE };
    }

    /// Carries out `f` as one instruction (`StateCheck`): what it changes with no event is judged once it is done, and, within
    /// a resolution, is one change however many it makes.
    /// The outermost one open is the unit of one continuous effect too (`effect_scope`, CR 613.6): every change of a layer
    /// it makes from one source is a part of that effect, until a sentence ends inside it (`end_sentence`). And "for as long
    /// as" durations are judged once it is done, not between its effects (`settle_begun`).
    pub(crate) fn instruction<T>(&mut self, f: impl FnOnce(&mut Self) -> T, done: impl FnOnce(&T) -> bool) -> T {
        let outermost = self.g.effect_scope.is_none();
        if outermost {
            self.g.effect_scope = Some(None);
        }
        self.g.check.depth = self.g.check.depth.saturating_add(1);
        let result = f(self);
        if outermost {
            // Part of the instruction, so what it ends is one change with what the instruction did.
            self.settle_begun();
            self.g.effect_scope = None;
        }
        self.g.check.depth = self.g.check.depth.saturating_sub(1);
        given::sync(self);
        let check = &mut self.g.check;
        if check.resolving.is_some() && check.depth == 1 && std::mem::take(&mut check.open) {
            check.done = true;
        } else if check.depth == 0 && done(&result) {
            // A run that suspended is redone with its answer, and judged then.
            self.judge_if_due();
        }
        result
    }

    /// A resolution changed the game with no event twice, and its card said neither that the two are one instruction nor
    /// that an instruction ended between them (`StateCheck`). Under `CANTRIP_VERIFY` (or a game's `verify`) that is refused, naming the card; a game
    /// goes on judging them together.
    #[cold]
    fn unsaid(&self) {
        if self.g.verify || layers::verifying() {
            let name = self.g.check.resolving.map_or("?", |id| self.cards().get(self.g.state.obj(id).card).name);
            panic!(
                "{name}'s resolution changed the game twice with no event between and said neither that the changes are one \
                 instruction (`Game::one_instruction`) nor that an instruction ended between them (`Game::end_sentence`): \
                 the state triggers can't tell when to judge it (CR 603.8, 608.2c)"
            );
        }
    }

    /// An event happened: it is recorded, then the triggers it causes are found - the continuous effects that read the
    /// history seeing it (CR 603.10), each trigger's own question about the past seeing the history as it was just before it
    /// (`Game::history_end`, `cantrip_api::history`).
    pub fn emit(&mut self, event: Event) {
        ops::settle_at_once(self);
        let start = self.g.log.len();
        self.record(event);
        library_visibility::sync(self);
        settle::collect_triggers(self, &event, None, start);
    }

    /// `emit`, of an event that names an ability, and `record_by`'s word of which instance of it: in the history before anything
    /// the event triggers is.
    pub(crate) fn emit_by(&mut self, event: Event, instance: AbilityAcquisition) {
        ops::settle_at_once(self);
        let start = self.g.log.len();
        self.record_by(event, instance);
        library_visibility::sync(self);
        settle::collect_triggers(self, &event, None, start);
    }

    /// Records an event that names an ability and, where that is not its source's own text, which instance of it
    /// (`Event::ByInstance`, CR 113.2c).
    pub(crate) fn record_by(&mut self, event: Event, instance: AbilityAcquisition) {
        self.record(event);
        if instance != AbilityAcquisition::OWN {
            self.record(Event::ByInstance { instance });
            // A permission or an alternative cost an ability gives, used: an activation is kept as it begins.
            let grant = match event {
                Event::PaidAlternative { by, .. } | Event::LandPlayed { granted_by: by, .. } => by,
                Event::Cast(cast) => cast.by,
                _ => return,
            };
            given::used(self, grant.object, self.g.cards.linked_card(grant.ability.card), instance.acquired);
        }
    }

    /// Events that happened together (CR 603.2c): triggers are collected over the whole batch, so a "one or more"
    /// ability triggers once. `before` is the battlefield before them and the journal's mark then, for look-back
    /// abilities (CR 603.10a).
    pub fn emit_batch(&mut self, events: &[Event], before: Option<settle::Before>) {
        self.emit_batch_at(events, before);
    }

    /// `emit_batch`, returning the serial of the batch's first record.
    pub(crate) fn emit_batch_at(&mut self, events: &[Event], before: Option<settle::Before>) -> usize {
        let start = self.record_batch(events);
        library_visibility::sync(self);
        settle::collect_batch(self, events, before, start);
        start
    }

    /// The faces of `n` coins `player` flips together, true the first face, a win where the flips are `called` and otherwise
    /// heads. Each static ability that replaces a flip with two, one ignored (`static_rules::coin_doublers`: Krark's Thumb),
    /// doubles every coin the ones before it made (CR 616.1), so a coin with `k` of them is flipped 2^k times and all but one
    /// flip ignored. Every coin of the set is flipped before `player` chooses which to ignore (the ruling of 2019-01-25), and
    /// one that came up the same way each time asks nothing. An ignored flip never happened (CR 614.6): only the kept result
    /// is made an event. With a question unanswered the run goes on with any result, and is replayed with the answer (see `ask_core`).
    fn coin_faces(&mut self, player: PlayerId, n: u32, called: bool) -> Vec<bool> {
        let doublers = static_rules::coin_doublers(self, self.cards(), player);
        let Some(&source) = doublers.first() else { return (0..n).map(|_| self.roll_face(2) == 1).collect() };
        let flips = 1u64.checked_shl(doublers.len() as u32).unwrap_or(u64::MAX);
        let mut set: Vec<Option<bool>> = (0..n)
            .map(|_| {
                let first = self.roll_face(2) == 1;
                // A coin that has come up both ways has both to choose from, whatever the rest of its flips would be.
                (1..flips).all(|_| (self.roll_face(2) == 1) == first).then_some(first)
            })
            .collect();
        for coin in 0..set.len() {
            if set[coin].is_some() {
                continue;
            }
            let modes = [true, false]
                .map(|face| {
                    let mut set = set.clone();
                    set[coin] = Some(face);
                    Label::CoinFlip { called, coin, set }
                })
                .to_vec();
            let ask = RequestKind::ChooseModes { source, modes, eligible: vec![0, 1], count: 1, at_most: 0, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
            set[coin] = Some(!matches!(self.ask_core(player, ask, false), Ok(Answer::Modes(kept)) if kept == [1]));
        }
        set.into_iter().map(|face| face == Some(true)).collect()
    }

    /// The result of a die `player` rolled that came to `result`, once they have applied the static abilities that let them change it
    /// (CR 706.2a, `CardDef::roll_modifiers`): "you may [cost]. If you do, increase or decrease the result by 1". They choose
    /// one at a time (CR 706.2b), seeing what the result has become, and each ability is applied at most once to a roll. The
    /// roll is recorded only after this, so what triggers on it sees the result it has in the end. With a question unanswered
    /// the run goes on with the result as it is, and is replayed with the answer (see `ask_core`).
    fn modified_result(&mut self, player: PlayerId, mut result: i32) -> i32 {
        let mut applied: Vec<Asker> = Vec::new();
        loop {
            let mut offered = static_rules::roll_modifiers(self, self.cards(), player);
            offered.retain(|(_, by)| !applied.contains(by));
            let Some(&(_, first)) = offered.first() else { return result };
            let mut modes = vec![Label::DieResult { result, cost: None }];
            modes.extend(offered.iter().flat_map(|(rule, _)| [result + 1, result - 1].map(|result| Label::DieResult { result, cost: Some(rule.cost) })));
            let eligible = (0..modes.len() as u8).collect();
            let ask = RequestKind::ChooseModes { source: first.source, modes, eligible, count: 1, at_most: 0, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
            let chosen = match self.ask_core(player, ask, false) {
                Ok(Answer::Modes(chosen)) => chosen.first().copied().unwrap_or(0) as usize,
                _ => return result,
            };
            let Some(&(rule, by)) = chosen.checked_sub(1).and_then(|k| offered.get(k / 2)) else { return result };
            match (rule.pay)(self, &by) {
                Ok(true) => {}
                Ok(false) => { applied.push(by); continue }
                Err(_) => return result,
            }
            if let (true, Some(this)) = (rule.once_each_turn, by.instance()) {
                self.record_by(Event::Done { source: by.source, ability: this.ability, player }, this.acquisition);
            }
            applied.push(by);
            result += if chosen % 2 == 1 { 1 } else { -1 };
        }
    }

    /// `player` flips `n` coins together (CR 705.1), each made a result by `natural` from its face (the first face wins, or is
    /// heads; `coin_faces`), unless an effect says what they come to (CR 705.3, `static_rules::coin_flips_won_on_heads`): asked once of the
    /// whole set before any is flipped, it ignores the coins' faces, and each comes up heads and is won. The flips happen
    /// together (CR 603.2c).
    fn flip_together(&mut self, player: PlayerId, n: u32, natural: fn(bool) -> CoinFlip) -> Vec<CoinFlip> {
        let fixed = static_rules::coin_flips_won_on_heads(self, self.cards(), player);
        let results: Vec<CoinFlip> = if fixed {
            vec![CoinFlip::WonHeads; n as usize]
        } else {
            self.coin_faces(player, n, natural(true) == CoinFlip::Won).into_iter().map(natural).collect()
        };
        let events: Vec<Event> = results.iter().map(|&result| Event::CoinFlipped { player, result }).collect();
        self.emit_batch(&events, None);
        results
    }

    /// Records simultaneous events that have occurred, returning their prior-history boundary. Damage records its
    /// dealt-damage events before damage triggers (CR 120.4b), then only its results when they occur (CR 120.4c-d).
    /// Both trigger phases retain the first boundary for matchers; layer queries see all events recorded so far.
    pub(crate) fn record_batch(&mut self, events: &[Event]) -> usize {
        ops::settle_at_once(self);
        let start = self.g.log.len();
        // Attachments that became attached in one event say so of all but the first (`Event::Attached`).
        let mut attached = false;
        for &event in events {
            let event = match event {
                Event::Attached { attachment, to, entering, .. } => Event::Attached { attachment, to, together: std::mem::replace(&mut attached, true), entering },
                event => event,
            };
            self.record_only(event);
        }
        if self.s().settle_held.get() == 0 { world::sync(self); }
        given::sync(self);
        start
    }

    /// The natural results of `dice` dice `player` rolls together, with the dice an effect has them roll besides, as many
    /// ignored (CR 706.6): the lowest for each static ability that says so (`static_rules::extra_dice`), and one its controller
    /// chooses for each effect about the player's next roll (`EffectKind::NextRollOneMoreAndIgnoreOne`), which this uses up. Which
    /// kind is applied first (CR 616.1) makes no difference: either way the lowest goes, and any one of the others can go with it.
    /// An ignored roll never happened, so only the others are ever recorded.
    fn natural_results(&mut self, player: PlayerId, sides: u32, dice: usize) -> Vec<u32> {
        let (mut naturals, choosers) = self.roll_together(player, sides, dice);
        for (chooser, source) in choosers {
            let ignored = self.roll_to_ignore(chooser, source, &naturals);
            naturals.remove(ignored);
        }
        naturals
    }

    /// `natural_results` as the dice have just fallen: the lowest ignored where a static ability says so, and who has yet to choose one
    /// to ignore, each by the effect of a source, in turn order (CR 101.4).
    fn roll_together(&mut self, player: PlayerId, sides: u32, dice: usize) -> (Vec<u32>, Vec<(PlayerId, ObjectId)>) {
        let extra = static_rules::extra_dice(self, self.cards(), player) as usize;
        let once = |e: &ContinuousEffect| e.kind == EffectKind::NextRollOneMoreAndIgnoreOne(player);
        let mut choosers: Vec<(PlayerId, ObjectId)> = self.s().effects.iter().filter(|e| once(e)).map(|e| (e.controller, e.source)).collect();
        if !choosers.is_empty() {
            if choosers.len() > 1 {
                let apnap: Vec<PlayerId> = self.s().apnap().collect();
                choosers.sort_by_key(|(chooser, _)| apnap.iter().position(|p| p == chooser));
            }
            self.st().effects_retain(|e| !once(e));
            // An effect that ends changes the game with no event (CR 603.8).
            self.state_changed();
        }
        let mut naturals: Vec<u32> = (0..dice + extra + choosers.len()).map(|_| self.roll_face(sides)).collect();
        for _ in 0..extra {
            let lowest = (0..naturals.len()).min_by_key(|&i| naturals[i]).expect("the dice an effect adds were rolled");
            naturals.remove(lowest);
        }
        (naturals, choosers)
    }

    /// Which of the dice rolled together, which show `naturals`, `chooser` ignores, by the effect of `source`: they see every one
    /// first. Dice that show the same are one choice, and where all do there is none. With the question unanswered the run goes on
    /// with the first ignored, and is replayed with the answer (see `ask_core`).
    fn roll_to_ignore(&mut self, chooser: PlayerId, source: ObjectId, naturals: &[u32]) -> usize {
        let mut shown = naturals.to_vec();
        shown.sort_unstable();
        shown.dedup();
        if shown.len() == 1 {
            return 0;
        }
        let modes: Vec<Label> = shown.iter().map(|&natural| Label::IgnoredRoll { natural }).collect();
        let eligible = (0..modes.len() as u8).collect();
        let ask = RequestKind::ChooseModes { source, modes, eligible, count: 1, at_most: 0, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
        let chosen = match self.ask_core(chooser, ask, false) {
            Ok(Answer::Modes(chosen)) => chosen.first().copied().unwrap_or(0) as usize,
            _ => 0,
        };
        naturals.iter().position(|&natural| natural == shown[chosen]).expect("a roll that was offered")
    }

    /// The natural result of the one die each of `players` rolls at one time (CR 608.2e), `natural_results` of each: every die is
    /// rolled, and told where someone is to choose a roll to ignore, before the first choice is made.
    fn natural_result_each(&mut self, players: &[PlayerId], sides: u32) -> Vec<u32> {
        let mut thrown: Vec<(Vec<u32>, Vec<(PlayerId, ObjectId)>)> = players.iter().map(|&player| self.roll_together(player, sides, 1)).collect();
        if thrown.iter().any(|(_, choosers)| !choosers.is_empty()) {
            for (&player, (naturals, _)) in players.iter().zip(&thrown) {
                for &natural in naturals {
                    self.tell_die(player, natural as i32);
                }
            }
        }
        // The choices about all of the dice are made in turn order (CR 101.4), as those about one player's are.
        let mut choices: Vec<(usize, PlayerId, ObjectId)> =
            thrown.iter().enumerate().flat_map(|(at, (_, choosers))| choosers.iter().map(move |&(chooser, source)| (at, chooser, source))).collect();
        if choices.len() > 1 {
            let apnap: Vec<PlayerId> = self.s().apnap().collect();
            choices.sort_by_key(|&(_, chooser, _)| apnap.iter().position(|&p| p == chooser));
        }
        for (at, chooser, source) in choices {
            let ignored = self.roll_to_ignore(chooser, source, &thrown[at].0);
            thrown[at].0.remove(ignored);
        }
        thrown.into_iter().map(|(naturals, _)| naturals[0]).collect()
    }

    /// `natural_results` of `dice` dice, one or more, all but the highest ignored.
    fn highest_rolled(&mut self, player: PlayerId, sides: u32, dice: u32) -> u32 {
        self.natural_results(player, sides, dice as usize).into_iter().max().expect("one die at least is rolled")
    }

    /// What the dice `player` rolled together, which show `naturals`, show once they have had some rolled again (`rerolls`). A die
    /// rolled again was not rolled before (CR 706.2b, 706.6), so nothing sees its first result; rolling them again is a roll of that
    /// many dice, which an effect that has them roll more dice applies to as well (CR 614.1a).
    fn rerolled(&mut self, player: PlayerId, sides: u32, mut naturals: Vec<u32>) -> Vec<u32> {
        loop {
            let again = self.rerolls(player, &naturals);
            if again.is_empty() {
                return naturals;
            }
            let fresh = self.natural_results(player, sides, again.len());
            for (die, natural) in again.into_iter().zip(fresh) {
                naturals[die] = natural;
            }
        }
    }

    /// Records the dice rolled at one time (CR 603.2c), each with the player who rolled it, and ends what lasts until such a result.
    fn record_rolls(&mut self, sides: u32, rolls: &[(PlayerId, Roll)]) {
        let events: Vec<Event> =
            rolls.iter().map(|&(player, roll)| Event::DieRolled { player, sides: sides as u8, natural: roll.natural as u8, result: roll.result }).collect();
        self.emit_batch(&events, None);
        for (_, roll) in rolls {
            self.end_effects_until_rolled(roll.result);
        }
    }

    /// Tells every player what the die `player` rolled shows, or comes to, before the roll is recorded: known to those who decide
    /// after it what becomes of theirs, rolled at the same time (CR 101.4b, `roll_die_each`).
    fn tell_die(&mut self, player: PlayerId, shown: i32) {
        let source = self.resolving().map_or(ObjectId::NONE, |item| item.object);
        self.record_only(Event::Chose { player, source, choice: ChoiceMade::Die(shown), to: ChosenTo::Choose });
    }

    /// Which of the dice `player` just rolled together, which show `naturals`, they have rolled again (`CardDef::rerolls`): "once
    /// each turn, you may pay [cost] to reroll one or more dice you rolled". Each such ability not yet used this turn asks once, in
    /// timestamp order, before any modifier and before the rolls are recorded, so what triggers on a roll sees only the last one.
    /// With a question unanswered the dice stand, and the run is replayed with the answer (see `ask_core`).
    fn rerolls(&mut self, player: PlayerId, naturals: &[u32]) -> Vec<usize> {
        for (rule, by) in static_rules::rerolls(self, self.cards(), player) {
            if let Ok(again) = (rule.pay)(self, &by, naturals)
                && !again.is_empty()
            {
                if let Some(this) = by.instance() {
                    self.record_by(Event::Done { source: by.source, ability: this.ability, player }, this.acquisition);
                }
                return again;
            }
        }
        Vec::new()
    }

    /// Ends the effects that last "until any player rolls" `result` (`Duration::EndOfTurnOrRolled`), as that is rolled.
    fn end_effects_until_rolled(&mut self, result: i32) {
        let over = |e: &ContinuousEffect| matches!(e.duration, Duration::EndOfTurnOrRolled(n) if i32::from(n) == result);
        if self.s().effects.iter().any(over) {
            self.st().effects_retain(|e| !over(e));
            ops::settle_lasting_and_control(self);
            // An effect that ends changes the game with no event (CR 603.8).
            self.state_changed();
        }
    }

    /// Records an event in the history without looking for triggers: the records no ability triggers on, or an event
    /// whose triggers are collected separately at the time the rules require.
    /// Random choices in a hypothetical resolution branch over every possible outcome (CR 106.7, 705, 706).
    /// Actual games keep their ordinary generator and scripted faces.
    fn roll_face(&mut self, sides: u32) -> u32 {
        if self.g.hypothetical_chance.is_some() {
            self.chance(sides) + 1
        } else {
            self.g.state.roll_die(sides)
        }
    }

    pub(crate) fn random_below(&mut self, bound: u32) -> u32 {
        if self.g.hypothetical_chance.is_some() {
            self.chance(bound)
        } else {
            self.g.state.random(bound)
        }
    }

    /// A chance operation's outcome in a hypothetical run (`mana::yields::HypotheticalChance`), one of `count`.
    fn chance(&mut self, count: u32) -> u32 {
        let run = speculate::Run::of(self);
        let cursor = self.cursor;
        self.g.hypothetical_chance.as_mut().map_or(0, |chance| chance.choose(count, cursor, run))
    }
    pub fn record(&mut self, event: Event) {
        self.record_only(event);
        if self.s().settle_held.get() == 0 { world::sync(self); }
        given::sync(self);
    }

    /// A batch appends all its events before history-dependent characteristics are synchronized.
    fn record_only(&mut self, event: Event) {
        let turn = self.g.state.turn;
        let cause = self.cause();
        let serial = self.g.log.len() as u32;
        self.g.log.push(Record { serial, turn: turn.number, step: turn.step(), active: turn.active, cause, event });
    }

    /// The controller of the spell or ability whose effect is running (CR 101.2): what it causes a player to do - discard,
    /// sacrifice, search - it is "a spell or ability [that player] controls" that causes. What a replacement effect or a mana
    /// ability does is that effect's own, so its controller's (`Cx::doer`, CR 609.1, 614.1a, 605.3b): a discard Chains of
    /// Mephistopheles has a player make in place of a draw is caused by Chains, not by the spell that had them draw. None for
    /// a player's own action, the turn's, or the rules'.
    pub fn effect_controller(&self) -> Option<PlayerId> {
        if let Some(doer) = self.doer {
            return Some(doer);
        }
        match self.cause() {
            Cause::Spell(_) | Cause::Ability { .. } => self.resolving().map(|i| i.controller),
            _ => None,
        }
    }

    /// The controller of the triggered ability whose own instructions are being carried out (CR 603.1, 608.2c): what it does,
    /// "a triggered ability [that player] controls" causes. None for a spell, an activated ability, and what a replacement
    /// effect or a mana ability does in the middle of one (`Cx::doer`), as for `effect_controller`.
    pub(crate) fn triggered_ability_controller(&self) -> Option<PlayerId> {
        if self.doer.is_some() {
            return None;
        }
        self.instructing().filter(|i| i.kind == StackKind::Triggered).map(|i| i.controller)
    }

    /// The player doing what card code is doing now (CR 608.2, 609.1): the controller of the replacement effect or mana
    /// ability whose effect is being carried out (`Cx::doer`), else the player whose action the frame is, else the
    /// controller of the spell or ability resolving. What the rules themselves do names its player itself (the turn's lore
    /// counters, CR 715.3c; damage's counters, CR 120.3b-d), so no frame of the rules' own runs card code that puts counters
    /// without one of these; the active player stands in should one ever do, and a debug build stops there.
    pub fn doer(&self) -> PlayerId {
        self.acting_player().unwrap_or_else(|| {
            debug_assert!(false, "card code acted with no player doing it");
            self.g.state.turn.active
        })
    }

    /// The action's actual player, if it has one. Unlike `doer`, this never substitutes a player for rules/setup.
    pub(crate) fn acting_player(&self) -> Option<PlayerId> {
        if let Some(p) = self.doer {
            return Some(p);
        }
        match self.g.state.agenda.get(self.frame).map(|f| f.kind) {
            Some(FrameKind::Act { player }) => Some(player),
            Some(FrameKind::Resolve { .. }) => self.resolving().map(|item| item.controller),
            _ => None,
        }
    }

    /// Runs `f` as `player`'s doing (`doer`): the effect of a replacement effect or a mana ability they control. Not for a
    /// player a resolving effect names to put counters (`Game::add_counters_by`): the rest of that effect - the continuous
    /// effects it begins (CR 611.2a) - stays its controller's.
    pub(crate) fn acting_as<T>(&mut self, player: PlayerId, f: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.doer.replace(player);
        let done = f(self);
        self.doer = outer;
        done
    }

    /// Counters one instruction of an effect puts (`Game::add_counters_together`, `add_counters_together_by`): what it puts on
    /// an object by one player is one placement on it, every kind together (CR 122.6, 608.2), and all of them are one event.
    fn put_counters_together(&mut self, puts: impl Iterator<Item = (PlayerId, ObjectId, CounterKind, i32)>, len: usize) {
        let mut placements: Vec<counters::Placement> = Vec::with_capacity(len);
        for (by, object, kind, amount) in puts.filter(|&(_, _, _, amount)| amount > 0) {
            match placements.iter_mut().find(|p| p.object == object && p.by == by) {
                Some(p) => p.counts[kind as usize] += amount,
                None => {
                    let mut counts = [0; CounterKind::COUNT];
                    counts[kind as usize] = amount;
                    placements.push(counters::Placement { object, counts, by });
                }
            }
        }
        counters::put_together(self, &placements, counters::How::Effect);
    }

    /// What the frame being run is doing, as an event's cause.
    pub(crate) fn cause(&self) -> Cause {
        let Some(frame) = self.g.state.agenda.get(self.frame) else { return Cause::Rules };
        match frame.kind {
            FrameKind::Act { player } => Cause::Player(player),
            FrameKind::BeginStep | FrameKind::Opening | FrameKind::EmptyMana => Cause::Turn,
            FrameKind::Resolve { .. } => match self.resolving() {
                Some(item) if item.kind == StackKind::Spell => Cause::Spell(item.object),
                Some(item) => Cause::Ability { source: item.object, ability: item.ability, controller: item.controller },
                None => Cause::Rules,
            },
            _ => Cause::Rules,
        }
    }

    /// Records mana being judged (`Cx::producing`), whoever's pool it goes to. A mana source holds it whole for tap
    /// replacements; a hypothetical stack resolution also adds it to its private pool for later instructions.
    fn hold(&mut self, produced: Produced) -> bool {
        match &mut self.producing {
            Some(held) if produced.amount > 0 => {
                held.push(produced);
                self.mana_source.is_some()
            }
            _ => false,
        }
    }


    /// Runs one immediate mana ability with its own history interval and activation X. Restores the enclosing
    /// activation even if this one suspends or cannot pay its costs (CR 605.3, 107.3k, 611.2b).
    pub(crate) fn with_mana_interval<T>(&mut self, source: ObjectId, f: impl FnOnce(&mut Self) -> T) -> T {
        let head = self.g.log.len() as u32;
        let outer_interval = self.g.mana_interval.replace(ManaInterval { source, since: head, tapped_since: head, resolution: head, cost_objects: Vec::new(), nested: Vec::new(), found: Vec::new() });
        let outer_x = self.g.mana_activation_x.take();
        let outer_rider = std::mem::take(&mut self.g.mana_rider);
        // A mana ability activated or resolving within an instruction (paying a cost the resolving ability asks for) is
        // another ability's: the continuous effects it makes are never parts of the instruction's (CR 613.6, `effect_scope`).
        let outer_effect = self.g.effect_scope.take();
        let done = f(self);
        self.g.effect_scope = outer_effect;
        self.g.mana_rider = outer_rider;
        self.g.mana_activation_x = outer_x;
        self.g.mana_interval = outer_interval;
        let end = self.g.log.len() as u32;
        if let Some(outer) = &mut self.g.mana_interval
            && end > head
        {
            outer.nested.push((head, end));
        }
        done
    }

    /// Whether a mana ability is being activated or is resolving (CR 605.3, 605.4a): what happens now is part of it, and the
    /// triggered mana abilities it triggers (CR 605.1b) resolve as it ends rather than wait on the stack.
    pub(crate) fn within_mana_ability(&self) -> bool {
        self.g.mana_interval.is_some()
    }

    /// A triggered mana ability that an event of the mana ability under way triggered (CR 605.1b), kept to resolve as that
    /// ends (CR 605.4a, `ManaInterval::found`). False, and kept nowhere, when no mana ability is under way.
    pub(crate) fn mana_trigger_found(&mut self, trigger: cantrip_state::PendingTrigger) -> bool {
        let head = self.g.log.len() as u32;
        let Some(interval) = &mut self.g.mana_interval else { return false };
        interval.found.push((head, trigger));
        true
    }

    /// The first of the triggered mana abilities kept for the mana ability under way (`mana_trigger_found`) that was found by
    /// the history's position `at`, taken out to resolve.
    pub(crate) fn take_mana_trigger_found(&mut self, at: u32) -> Option<cantrip_state::PendingTrigger> {
        let interval = self.g.mana_interval.as_mut()?;
        if interval.found.first().is_some_and(|&(head, _)| head <= at) { Some(interval.found.remove(0).1) } else { None }
    }

    /// What the source of mana added now is (CR 106.3, 107.4h), kept with the mana (`ManaFrom::kinds`): its type line as it
    /// produces it, or as it last was if it has left, sacrificed for its own mana (CR 608.2h). A player's own mana ability has
    /// no source and is nothing.
    fn mana_source_kinds(&self) -> SourceKinds {
        let source = self.mana_source();
        if source == ObjectId::NONE {
            return SourceKinds::NONE;
        }
        // A type line is settled by layer 4 at the latest: the layers after it are not worked out for it. One that has phased
        // out is as it last was, as one that has left is (CR 608.2h, `layers::source_chars`).
        let chars = match self.g.state.phased_last_known(source) {
            Some(_) => layers::source_chars(self.g.cards, &self.g.state, &self.g.log, source),
            None => layers::chars_before(self.g.cards, &self.g.state, &self.g.log, source, Layer::Color),
        };
        // An object that has left keeps the zone it was in as it did.
        let zone = self.g.state.obj(source).zone;
        let permanent = zone.is(ZoneKind::Battlefield) || zone.is(ZoneKind::PhasedOut);
        SourceKinds::of_source(chars.supertypes, chars.types, chars.subtypes, permanent)
    }

    /// The source of mana added now (CR 106.3): the mana ability's source while one runs, else the spell resolving or the
    /// source of the ability resolving; none for a player's own mana ability (CR 605.1a) or anything else.
    pub(crate) fn mana_source(&self) -> ObjectId {
        self.mana_source.or_else(|| self.resolving().map(|i| i.object)).unwrap_or(ObjectId::NONE)
    }

    /// The spell or ability resolving, when the frame being run is its resolution: the item the frame was made for, found by
    /// its serial (`FrameKind::Resolve`) - not the top of the stack, where a spell it casts or a copy it makes goes (CR
    /// 608.2g, 707.10). One that has left the stack as it resolves (Time Spiral exiling itself) is as it last was there.
    pub(crate) fn resolving(&self) -> Option<&StackItem> {
        let FrameKind::Resolve { serial } = self.g.state.agenda.get(self.frame)?.kind else { return None };
        let s = &self.g.state;
        s.stack.iter().rev().find(|i| i.serial == serial).or_else(|| s.left_stack.iter().rev().find(|i| i.serial == serial))
    }

    /// Whether a search of `library`'s library by `player` now is part of a search the effect being carried out has already
    /// had them make (`Game::searching`): "An effect may instruct a player to search a library for one or more cards more than
    /// once before instructing a player to shuffle that library. This is the same as a single instruction for that player to
    /// search that library for all those cards. The player searches that library only once." (CR 701.23h). The effect is the
    /// resolving spell's or ability's own instructions (`instructing`): a search a replacement effect or a mana ability has a
    /// player make in the middle of it is another effect's. Asked of the history, back from now: a search of that library by
    /// that player that this resolution recorded (its cause, `Cx::cause`) says yes, unless a shuffle of that library came
    /// after it, whatever shuffled it; an earlier resolution of the same ability - two activations resolving one after the
    /// other, each its own effect - ends at its `Event::Resolved`, recorded with the same cause, and the walk stops there, as it
    /// does where the item was put on the stack (`StackItem::since`). A search of another library, or another player's
    /// search, in between changes nothing: the rule is of one player and one library.
    pub(crate) fn search_goes_on(&self, player: PlayerId, library: PlayerId) -> bool {
        let Some(item) = self.instructing() else { return false };
        let since = (item.since as usize).min(self.g.log.len());
        let cause = self.cause();
        cantrip_api::history::note_read();
        for r in self.g.log[since..].iter().rev() {
            match r.event {
                Event::Shuffled { player: shuffled, .. } if shuffled == library => return false,
                Event::Searched { player: p, library: l } if r.cause == cause && p == player && l == library => return true,
                Event::Resolved { .. } if r.cause == cause => return false,
                _ => {}
            }
        }
        false
    }

    /// The spell or ability resolving while its own instructions are carried out (CR 608.2c, `Query::instructing`): not while
    /// a mana ability resolves in the middle of it (CR 605.3b), nor while a replacement or prevention effect does what it
    /// does besides changing the event (CR 614.1a, 615.5).
    pub(crate) fn instructing(&self) -> Option<&StackItem> {
        if self.g.check.replacement_callback || self.mana_source.is_some() || self.g.mana_interval.is_some() {
            return None;
        }
        self.resolving()
    }

    /// Runs `f` reading the resolving ability's own text, or (`own` false) every other ability's: `Game::own_text`. What the
    /// resolving ability's condition, targets and instructions read of its source's words is the ability's text as it was put
    /// on the stack (CR 113.7a); what the engine asks of other abilities in the middle of them - what triggers, what replaces
    /// an event - is each one's own text, its source's now.
    pub(crate) fn own_text<T>(&mut self, own: bool, f: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.g.own_text.replace(own);
        let effect = self.g.effect_words.replace(None);
        let result = f(self);
        self.g.effect_words.set(effect);
        self.g.own_text.set(outer);
        result
    }

    /// Reads `source`'s text as an ability of it that is taken up has it, until the guard drops: every function of the ability
    /// - its condition, its costs, its targets and what its effect names - asks `Query::words` of its source, and reads
    /// `words`, the words of the text that gave the ability (CR 612.3: a text change on an object changes no ability an effect
    /// gave it; `activate::ability_words`), or its source's where the ability is its source's own. One scope is set where the
    /// ability is taken up - as it is offered, as it is announced, as its forecast is made - so no question asked of it has to
    /// name them, and a card's file never does. What the engine asks of other abilities meanwhile is their text
    /// (`Query::others_text`). Nothing in a game no text change has touched: `words` isn't worked out, and no text reads
    /// anything but its printed words.
    #[inline]
    pub(crate) fn ability_text(&self, source: ObjectId, words: impl FnOnce() -> Words) -> AbilityText<'_> {
        let mut scope = AbilityText { own: &self.g.own_text, text: &self.g.effect_words, outer: None };
        if self.g.state.text_changed {
            let words = words();
            scope.outer = Some((self.g.own_text.replace(true), self.g.effect_words.replace(Some((source, words, 0, None)))));
        }
        scope
    }

    /// `ability_text` around a run that changes the game: `f` announces, pays for or carries out the ability of `source` whose
    /// text is `words`, kept as the ability was taken up, whatever becomes of the source or its text meanwhile (CR 113.7a).
    pub(crate) fn as_ability<T>(&mut self, source: ObjectId, words: Words, f: impl FnOnce(&mut Self) -> T) -> T {
        if !self.g.state.text_changed && words.is_printed() {
            return f(self);
        }
        self.own_text(true, |cx| {
            cx.g.effect_words.set(Some((source, words, 0, None)));
            f(cx)
        })
    }

    /// Execute the remaining instructions of a resolved effect using its creation text.
    pub(crate) fn effect_text<T>(&mut self, effect: &ContinuousEffect, f: impl FnOnce(&mut Self) -> T) -> T {
        self.own_text(true, |cx| {
            cx.g.effect_words.set(Some((effect.source, effect.words, effect.kind.replacement_value(), effect.kind.replacement_player())));
            f(cx)
        })
    }

    /// The creation text retained by a granted ability, replacement, prevention or lasting rule (CR 611.2c, 113.7a).
    pub(crate) fn granting_words(&self, source: ObjectId, kind: EffectKind) -> Words {
        if matches!(kind, EffectKind::AddAbility(_) | EffectKind::Enchant(_) | EffectKind::Replacement { .. } | EffectKind::ReplacementRule { .. } | EffectKind::Prevention { .. } | EffectKind::LastingRule { .. }
            | EffectKind::BlockRestriction { .. } | EffectKind::SpellCostChange { .. }) {
            Query::words(self, source)
        } else { Words::NONE }
    }

    /// The words of the text asking `kind` (`Request::words`): its source's, as this run reads them where it asks - a
    /// resolving ability's own text as it was put on the stack (CR 113.7a), a resolved effect's as it was created - for a
    /// question its card words (`RequestKind::worded_by`) - or `text`, where the asking text's words are not its source's
    /// (`ask_core_in`). None where they are printed - which the question is then judged in (`validate::as_asked`), whatever
    /// its source's text says now - and for any other question, so no other question pays for them and only a text change in
    /// effect allocates.
    fn asking_words(&self, kind: &RequestKind, text: Option<Words>) -> Option<Box<Words>> {
        // No text has read anything but its printed words in a game no text-changing effect has touched
        // (`GameState::text_changed`): one branch, and nothing looked up.
        if !self.g.state.text_changed {
            return None;
        }
        self.asking_words_changed(kind, text)
    }

    /// `asking_words` once a text change has been made: out of line so the `#[inline(always)]` asking path keeps only the guard.
    #[cold]
    #[inline(never)]
    fn asking_words_changed(&self, kind: &RequestKind, text: Option<Words>) -> Option<Box<Words>> {
        let source = kind.worded_by()?;
        let words = match text {
            Some(text) => text,
            // A choice of modes or of the ways of paying a cost its text names is asked as a spell is announced or an ability
            // activated (CR 601.2b, 602.2b): in the words of the ability being announced (`ability_text`), or the spell's own
            // text now - never in that of an ability of it resolving meanwhile, which `Query::words` reads while its own text
            // is (`own_text`). A triggered ability's modes are asked in its words (`text`, `settle::announce_trigger`).
            None if matches!(kind, RequestKind::ChooseModes { .. }) && !self.g.effect_words.get().is_some_and(|(of, ..)| of == source) => {
                cantrip_api::words(self.g.cards, &self.g.state, source)
            }
            None => Query::words(self, source),
        };
        (!words.is_printed()).then(|| Box::new(words))
    }

    /// `own_text(false, ..)` for a question asked of a shared `Cx`: the other abilities' text is read until the guard drops
    /// (`Query::others_text`).
    #[inline]
    pub(crate) fn others_text(&self) -> OthersText<'_> {
        OthersText::of(&self.g.own_text)
    }
}

/// Reads one ability's text while it lives (`Cx::ability_text`), and puts back what was read before as it drops.
pub(crate) struct AbilityText<'a> {
    own: &'a std::cell::Cell<bool>,
    text: &'a std::cell::Cell<Option<EffectText>>,
    outer: Option<(bool, Option<EffectText>)>,
}

impl Drop for AbilityText<'_> {
    #[inline]
    fn drop(&mut self) {
        if let Some((own, text)) = self.outer {
            self.own.set(own);
            self.text.set(text);
        }
    }
}

impl Query for Game {
    fn words(&self, id: ObjectId) -> Words {
        cantrip_api::words(self.cards, &self.state, id)
    }

    fn others_text(&self) -> OthersText<'_> {
        OthersText::of(&self.own_text)
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.activation
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.declaring.contains(&id)
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        crate::attach::host_allows(self, attachment, host, true)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        layers::enchanting_forbidden(self.cards, &self.state, &self.log, host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        layers::ability_giver(self.cards, &self.state, &self.log, asker.by?)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        ops::can_untap(self, self.cards, permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        ops::can_gain_life(self, self.cards, player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        static_rules::goaders(self, self.cards, creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        static_rules::colorless_as_damage_source(self, self.cards, source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        permissions::has_granted_way(self, self.cards, card)
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        static_rules::has_madness(self, self.cards, card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        permissions::has_given_flashback(self, self.cards, card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.cast_for.get().is_some_and(|cast| cast.spell == spell && cast.kind == Some(kind))
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        mana::yields::producible_types_in(self, permanent)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        speculate::speculate(self, item, settled, visit)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        ops::seen_by_all_in(self, id, false)
    }

    fn state(&self) -> &GameState {
        &self.state
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.cards.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.cards.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.cards.linked_to(&self.state, source)
    }

    fn events(&self) -> &[Record] {
        &self.log
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.cards.id_of(def)
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.cards.get(id)
    }

    fn card_table(&self) -> &CardTable {
        self.cards
    }

    fn chars(&self, id: ObjectId) -> Chars {
        layers::source_chars(self.cards, &self.state, &self.log, id)
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        layers::token_chars(self.cards, card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        layers::copiable_colors(self.cards, self.state(), id)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        layers::lost_all_abilities(self.cards, &self.state, &self.log, id)
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        layers::can_target(self.cards, &self.state, &self.log, asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        ops::things_it_could_target(&crate::resolve::Reader { cards: self.cards, state: &self.state, events: &self.log }, of)
    }
}

impl Query for Cx<'_> {
    /// A lasting replacement effect's `then` reads the number it fixed (`Cx::effect_text`).
    fn replacement_value(&self) -> u32 {
        self.g.effect_words.get().map_or(0, |(_, _, value, _)| value)
    }

    /// A lasting replacement rule's `then` reads the player it names (`Cx::effect_text`).
    fn replacement_player(&self) -> Option<PlayerId> {
        self.g.effect_words.get().and_then(|(_, _, _, player)| player)
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        crate::attach::host_allows(self, attachment, host, true)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        layers::enchanting_forbidden(self.g.cards, &self.g.state, &self.g.log, host, aura, attaching)
    }

    fn tapped_power(&self, creature: ObjectId, permanent: ObjectId, more: i32) -> i32 {
        static_rules::tapped_power(self, creature, self.chars(creature).power.unwrap_or(0).saturating_add(more), permanent)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        layers::ability_giver(self.g.cards, &self.g.state, &self.g.log, asker.by?)
    }
    fn mana_ability_cost_objects(&self, part: cantrip_api::CostPart) -> Vec<ObjectId> {
        self.g.mana_interval.as_ref().into_iter().flat_map(|i| &i.cost_objects)
            .filter_map(|&(origin, p, o)| (origin == CostOrigin::CastingWay && p == part).then_some(o)).collect()

    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        ops::can_untap(self, self.cards(), permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        ops::can_gain_life(self, self.cards(), player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        static_rules::goaders(self, self.cards(), creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        static_rules::colorless_as_damage_source(self, self.cards(), source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        permissions::has_granted_way_as_cast(self, card, None).unwrap_or_else(|| permissions::has_granted_way(self, self.cards(), card))
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        static_rules::has_madness(self, self.cards(), card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        permissions::has_given_flashback(self, self.cards(), card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.g.casting_for(spell, kind)
    }

    fn mana_ability_x(&self) -> Option<u32> {
        self.g.mana_activation_x
    }

    fn instructing(&self) -> Option<&StackItem> {
        Cx::instructing(self)
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.g.activation
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.g.declaring.contains(&id)
    }

    fn effect_controller(&self) -> Option<PlayerId> {
        Cx::effect_controller(self)
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        mana::yields::producible_types(self, permanent)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        speculate::speculate(self.g, item, settled, visit)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        ops::seen_by_all(self, id, false)
    }

    fn state(&self) -> &GameState {
        &self.g.state
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.g.cards.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.g.cards.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.g.cards.linked_to(&self.g.state, source)
    }

    fn events(&self) -> &[Record] {
        &self.g.log[..self.g.history_end.unwrap_or(self.g.log.len()).min(self.g.log.len())]
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.g.cards.id_of(def)
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.g.cards.get(id)
    }

    fn card_table(&self) -> &CardTable {
        self.g.cards
    }

    fn chars(&self, id: ObjectId) -> Chars {
        match &self.entering {
            Some(e) if e.object == id => e.chars,
            _ => layers::source_chars(self.g.cards, &self.g.state, &self.g.log, id),
        }
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        layers::token_chars(self.g.cards, card, copy)
    }

    /// A permanent about to enter has the mana value it would have on the battlefield (CR 614.12): an {X} in its cost is 0
    /// there (CR 202.3e), whatever was chosen for it as a spell.
    fn mana_value(&self, id: ObjectId) -> u32 {
        match &self.entering {
            Some(e) if e.object == id => e.mana_value,
            _ => cantrip_api::mana_value_of(&|card| self.card(card), self.state(), id, &self.chars(id)),
        }
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        layers::copiable_colors(self.g.cards, &self.g.state, id)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        match &self.entering {
            Some(e) if e.object == id => e.lost,
            _ => layers::lost_all_abilities(self.g.cards, &self.g.state, &self.g.log, id),
        }
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        layers::can_target(self.g.cards, &self.g.state, &self.g.log, asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        ops::things_it_could_target(&self.reader(), of)
    }

    /// The words of `id`'s text (CR 612) - but, while one ability's own text is read, its source's are the ability's: for one
    /// taken up (`Cx::ability_text`) or a resolved effect (`Cx::effect_text`) the words it was given in or made with, and for
    /// the resolving one (`Cx::own_text`) the words it was put on the stack with (`StackItem::words`), whatever has changed the
    /// source's text since (CR 113.7a, 612.1). A spell reads its own, which a text change on the stack does change.
    fn words(&self, id: ObjectId) -> Words {
        if self.g.own_text.get() {
            match self.g.effect_words.get() {
                Some((source, words, ..)) if source == id => return words,
                Some(_) => {}
                None => {
                    if let Some(item) = self.resolving()
                        && item.kind != StackKind::Spell
                        && item.object == id
                    {
                        return item.words;
                    }
                }
            }
        }
        cantrip_api::words(self.g.cards, &self.g.state, id)
    }

    fn others_text(&self) -> OthersText<'_> {
        Cx::others_text(self)
    }
}

impl Cx<'_> {
    /// The game as this frame has it, read only.
    pub(crate) fn reader(&self) -> crate::resolve::Reader<'_> {
        crate::resolve::Reader { cards: self.g.cards, state: &self.g.state, events: &self.g.log }
    }

    /// `Query::chars`, borrowed where the object has its card's own values and nothing changes them (`layers::CharsRef`):
    /// for the hot reads that only look, so a card's printed values are not copied for each.
    pub(crate) fn chars_ref(&self, id: ObjectId) -> layers::CharsRef<'_> {
        match &self.entering {
            Some(e) if e.object == id => layers::CharsRef::Printed(&e.chars),
            _ => layers::source_chars_ref(self.g.cards, &self.g.state, &self.g.log, id),
        }
    }

    /// Every keyword something says `id` can't have (CR 113.11).
    fn banned_keywords(&self, id: ObjectId) -> Keywords {
        layers::banned_keywords(self.g.cards, &self.g.state, &self.g.log, id)
    }

    /// What a sacrifice or a destruction did (`LeftBattlefield`): the new objects it returned, and the permanents whose own
    /// moves made them, a merged permanent once (CR 731.2, 731.3c; `Query::permanents_left`).
    fn left_battlefield(&self, objects: Vec<ObjectId>) -> LeftBattlefield {
        LeftBattlefield::new(self.permanents_left(&objects), objects)
    }

    /// The sacrifice of an entering object's own replacement, each permanent really sacrificed recorded with the entry
    /// (`Event::EntrySacrifice`), and whether a devour ability sacrificed it (CR 702.82b).
    fn entry_sacrifice(&mut self, entering: &Entering, player: PlayerId, permanents: &[ObjectId], devoured: bool) -> LeftBattlefield {
        // Asked by the text whose replacement is applying (`Entering::own`), the one it got in an exchange too (CR 612.5).
        let text = self.cards().linked_card(entering.own.unwrap_or_else(|| ops::entering_text(self, entering)));
        // Several permanents enter together: what their devour abilities sacrifice is sacrificed at the same time, once all have chosen.
        if devoured && self.g.devouring.is_some() {
            let named: Vec<ObjectId> = permanents.iter().copied().filter(|&id| ops::sacrificeable(self, player, id)).collect();
            for &sacrificed in &named {
                self.record(Event::EntrySacrifice { entering: entering.object, text, sacrificed, devoured });
            }
            self.s().moving_together.borrow_mut().extend(&named);
            self.g.devouring.iter_mut().for_each(|all| all.extend(&named));
            return LeftBattlefield::new(named, Vec::new());
        }
        let objects = ops::sacrifice(self, player, permanents);
        let left = self.left_battlefield(objects);
        for &sacrificed in left.permanents() {
            self.record(Event::EntrySacrifice { entering: entering.object, text, sacrificed, devoured });
        }
        left
    }

    /// Gives `player` a permission to play `what` under `grant` (CR 601.3, 305.1), made by the spell or ability resolving,
    /// which a cast or land play by it is recorded as made by - or, outside a resolution, by `fallback`'s own card.
    fn permit(&mut self, what: Playable, fallback: ObjectId, player: PlayerId, grant: PlayGrant) {
        let by = match self.cause() {
            Cause::Spell(spell) => Grant::new(spell, AbilityRef::spell(self.g.state.obj(spell).card)),
            Cause::Ability { source, ability, .. } => Grant::new(source, ability),
            _ => Grant::new(fallback, AbilityRef::spell(self.g.state.obj(fallback).card)),
        };
        self.permit_by(what, by, player, grant);
    }

    /// `permit`, for a permission `by` made, whatever is resolving: a static ability's (Opposition Agent's, `searching`).
    pub(crate) fn permit_by(&mut self, what: Playable, by: Grant, player: PlayerId, grant: PlayGrant) {
        let turn = self.g.state.turn.number;
        // Named apart from the permission the same ability gives for one card: the two may differ in what they let be paid. So
        // are the two foretell costs one card may have.
        let by = match what {
            Playable::ExiledWith { .. } => Grant { ability: AbilityRef::among_exiled(by.ability.card), ..by },
            Playable::Card(_) => match grant.foretell {
                Foretell::No => by,
                Foretell::Printed => Grant { ability: AbilityRef::foretold(by.ability.card), ..by },
                Foretell::ManaCostLess(_) => Grant { ability: AbilityRef::foretold_for_less(by.ability.card), ..by },
            },
        };
        // And so are two the same ability gives for one card on other terms (Nahiri, Forged in Fury's), each by its place (`Grant::nth`).
        let named = |p: &&PlayPermission| p.what == what && p.player == player && Grant { nth: 0, ..p.by } == by;
        let beside = self.g.state.permissions.iter().filter(named);
        let nth = match beside.clone().find(|p| p.grant == grant) {
            Some(same) => same.by.nth,
            None => beside.map(|p| p.by.nth + 1).max().unwrap_or(0),
        };
        let by = Grant { nth, ..by };
        let timestamp = if grant.is_an_ability() { self.g.state.timestamp() } else { 0 };
        let permission = PlayPermission { what, player, grant, by, turn, timestamp };
        // "Until you exile another card with [this]": this card is that other card, so the holder's last one from the same
        // object ends (CR 611.2a).
        if let Expiry::UntilAnotherExiledWith(_) = grant.expiry {
            self.g.state.permissions_retain(|p| !(p.player == player && p.grant.expiry == grant.expiry));
        }
        // A "for as long as you control" duration that is already over as it would begin does nothing (CR 611.2b).
        if self.g.state.permission_lasts(&permission) {
            self.g.state.permission_push(permission);
        }
    }

    /// The ability in the `nth` place of `source`'s abilities (`Chars::abilities()`), as linked abilities know it where an
    /// effect gave it (`layers::given_link`): what an `Asker` for it asks as (`Asker::by`). None, worked out at no cost, where nothing could
    /// have given anything an ability.
    pub(crate) fn link_nth(&self, source: ObjectId, chars: &Chars, nth: usize) -> Option<Linked> {
        if !layers::acquisition_possible(self.cards(), self.s()) {
            return None;
        }
        let slot = chars.abilities.iter().enumerate().filter(|(_, a)| a.is_some()).nth(nth).map(|(slot, _)| slot)?;
        let ability = chars.abilities[slot]?;
        let acquired = layers::acquired(self.cards(), self.s(), &self.g.log, source, chars, slot);
        layers::given_link(self.cards(), self.s(), source, ability, acquired)
    }

    /// The triggered ability `ability`, in the `nth` place of `source`'s abilities (`chars`), asked under `controller` as the
    /// ability it is (CR 113.2c, 607.5): its instance and its link (`layers::acquired_instance`), worked out only where an
    /// effect could have given anything an ability.
    pub(crate) fn triggered_asker(&self, source: ObjectId, controller: PlayerId, chars: &Chars, nth: usize, ability: AbilityRef) -> Asker {
        let (instance, by) = self.triggered_instance(source, chars, nth, ability);
        Asker::ability(source, controller, instance, by)
    }

    /// The instance of `triggered_asker`'s ability, and its link.
    pub(crate) fn triggered_instance(&self, source: ObjectId, chars: &Chars, nth: usize, ability: AbilityRef) -> (AbilityInstance, Option<Linked>) {
        let (mut by, mut instance) = (None, Acquired::OWN);
        if layers::acquisition_possible(self.cards(), self.s())
            && let Some(slot) = chars.abilities.iter().enumerate().filter(|(_, a)| a.is_some()).nth(nth).map(|(slot, _)| slot)
        {
            let acquired;
            (acquired, instance) = layers::acquired_instance(self.cards(), self.s(), &self.g.log, source, chars, slot);
            by = layers::given_link(self.cards(), self.s(), source, ability, acquired);
        }
        (AbilityInstance::new(ability, instance), by)
    }

    /// `link_nth` of `source` as it is now, its characteristics worked out only where an effect could have given it an
    /// ability.
    pub(crate) fn link_of_nth(&self, source: ObjectId, nth: usize) -> Option<Linked> {
        if !layers::acquisition_possible(self.cards(), self.s()) {
            return None;
        }
        self.link_nth(source, &self.chars(source), nth)
    }

    /// A spell or ability on the stack, as linked abilities know it (`Query::linked`), where that differs from an ability of
    /// its source's text: what an `Asker` for it asks as (`Asker::by`).
    pub(crate) fn link_of(&self, item: &StackItem) -> Option<Linked> {
        let by = self.linked(item);
        (by != self.g.cards.linked_to(&self.g.state, item.object)).then_some(by)
    }
    /// A question card code asks, as the rules let it be asked (CR 101.2): a discard the resolving spell or ability can't
    /// cause `player` to make is answered with nothing, unasked; and a choice of what to sacrifice takes only the permanents
    /// `player` can sacrifice now (`ops::sacrificeable`: not one another player controls, CR 701.21a, nor one that can't be
    /// sacrificed, nor any when `player` can't be made to sacrifice) - the rulings' "you can't try to sacrifice [it], fail,
    /// and therefore ignore the effect" - answered with
    /// nothing, unasked, when the rule then lets nothing be chosen. A choice of exactly N with fewer that can be then takes
    /// as many as it can (CR 701.21a). What is chosen to change zones as a permanent enters - to exile, discard, return or put
    /// anywhere - is never that object or one that moves with it (CR 614.13a, `ops::moves_already`), nor, to exile, a permanent the
    /// player's own resolving triggered ability can't cause them to exile (`ops::exilable`); a choice that moves
    /// nothing (what to copy, what to reveal) is not narrowed. Asked with nothing left to choose among public objects, it is
    /// answered with nothing, unasked. What left the game with a player who has left is not there to be chosen (CR 800.4a),
    /// though what they had is still known (CR 800.4i, `Query::permanents_of`).
    /// A choice of exactly so many, made as an effect resolves, that no choice among its cards can meet is made as far as it can
    /// be (`as_far_as_it_can_be`).
    fn as_allowed(&self, player: PlayerId, kind: RequestKind) -> Result<RequestKind, Answer> {
        // Whoever has left, at this question or long before it, and whatever the rest of the rule asks of what is left.
        let mut kind = if self.s().seats().all(|p| self.s().in_game(p)) {
            self.as_far_as_it_can_be(player, kind)?
        } else {
            self.without_departed(player, kind, false)?
        };
        // `cards` as `rule` lists them, but for those `allowed` refuses.
        let narrow = |rule: &mut Selection, cards: &[ObjectId], allowed: &dyn Fn(ObjectId) -> bool| {
            if cards.iter().any(|&c| rule.listed_card(c) && !allowed(c)) {
                let among: Vec<ObjectId> = cards.iter().copied().filter(|&c| rule.listed_card(c) && allowed(c)).collect();
                if let Count::Exactly(n) = rule.count
                    && among.len() < n as usize
                {
                    rule.count = Count::AsManyAsCan(n);
                }
                rule.among = Some(among);
            }
        };
        match &mut kind {
            RequestKind::ChooseCards { purpose: Purpose::Discard, .. }
                if self.effect_controller().is_some_and(|causer| !cantrip_api::may_cause(self, causer, player, CauseKind::Discard)) =>
            {
                Err(Answer::Cards(Vec::new()))
            }
            RequestKind::ChooseCards { purpose: Purpose::Sacrifice, source, cards, rule } => {
                narrow(rule, cards, &|c| ops::sacrificeable(self, player, c));
                // The player's own permanents are nothing to be shown: with none the rule lets be chosen, nothing is asked.
                let none = cantrip_api::select::Choice { chooser: player, source: *source, candidates: cards, selected: &[] };
                if !cantrip_api::select::judge(self, rule, &none).addable.any() {
                    return Err(Answer::Cards(Vec::new()));
                }
                self.as_far_as_it_can_be(player, kind)
            }
            // What the controller of a resolving triggered ability chooses to exile is what it can cause them to exile (CR 101.2,
            // 608.2d, `ops::exilable`); what they exile to pay a cost is the payment's to judge (`pay::bans`).
            RequestKind::ChooseCards { purpose, source, cards, rule }
                if changes_zones(*purpose)
                    && (!self.s().moving_together.borrow().is_empty()
                        || matches!(purpose, Purpose::Exile) && self.triggered_ability_controller() == Some(player)) =>
            {
                let own_exile = matches!(purpose, Purpose::Exile) && rule.pays.is_none() && self.triggered_ability_controller() == Some(player);
                let allowed = |c| !ops::moves_already(self, c) && (!own_exile || ops::exilable(self, c));
                if cards.iter().all(|&c| allowed(c)) {
                    return Ok(kind);
                }
                narrow(rule, cards, &allowed);
                let none = cantrip_api::select::Choice { chooser: player, source: *source, candidates: cards, selected: &[] };
                let hidden = cards.iter().any(|&c| matches!(self.s().obj(c).zone.kind(), ZoneKind::Hand | ZoneKind::Library));
                if !hidden && !cantrip_api::select::judge(self, rule, &none).addable.any() {
                    return Err(Answer::Cards(Vec::new()));
                }
                self.as_far_as_it_can_be(player, kind)
            }
            _ => Ok(kind),
        }
    }

    /// A choice of exactly so many cards made as an effect resolves, where its rule lets no choice of that many be made
    /// ("return a green creature you control to its owner's hand", that player controlling none; "two cards with different
    /// names" of two with one name): as many as can be are chosen (CR 101.3: "Any part of an instruction that's impossible to
    /// perform is ignored"; CR 609.3: "it does only as much as possible"). Asked for the exact number it would have no answer,
    /// and the game could not go on. Where that is none, nothing is asked - unless one of the cards is hidden (in a hand or a
    /// library, or face down): it is then asked all the same, and none is its answer, since a question left out would tell the
    /// other players that none of them fits (CR 400.2), and seeing the cards may be part of the effect.
    ///
    /// A cost is never paid in part (CR 118.3): a question that pays one (`Selection::pays`) is left as it is, and what offers
    /// a cost, or a "you may ... If you do", sees first that all of it can be done. Once a player has left the game,
    /// `without_departed` judges the question instead: what was offered before they left is done whole or not at all.
    ///
    /// The rule is judged here in the words the answer is judged in (`asking_words`, `validate::as_asked`).
    fn as_far_as_it_can_be(&self, player: PlayerId, mut kind: RequestKind) -> Result<RequestKind, Answer> {
        use cantrip_api::select;
        let search = matches!(kind, RequestKind::SearchLibrary { .. });
        if let RequestKind::ChooseCards { source, cards, rule, .. } | RequestKind::SearchLibrary { source, library: cards, rule, .. } = &mut kind
            && let Count::Exactly(n) = rule.count
            && rule.goal.is_none()
            && rule.pays.is_none()
            && !select::reachable(self, rule, player, *source, cards)
        {
            rule.count = Count::AsManyAsCan(n);
            let hidden = |&c: &ObjectId| self.s().obj(c).zone.kind().is_hidden() || self.s().obj(c).face_down_card();
            let none = select::Choice { chooser: player, source: *source, candidates: cards, selected: &[] };
            if !search && !select::judge(self, rule, &none).addable.any() && !cards.iter().any(hidden) {
                return Err(Answer::Cards(Vec::new()));
            }
        }
        Ok(kind)
    }
}

/// Whether what is chosen for `purpose` changes zones.
fn changes_zones(purpose: Purpose) -> bool {
    use cantrip_api::ChosenTo;
    match ChosenTo::of(purpose) {
        ChosenTo::Sacrifice
        | ChosenTo::Discard
        | ChosenTo::Exile
        | ChosenTo::Destroy
        | ChosenTo::ReturnToHand
        | ChosenTo::PutIntoHand
        | ChosenTo::PutOntoBattlefield
        | ChosenTo::PutOnTop
        | ChosenTo::PutOnBottom
        | ChosenTo::PutIntoGraveyard => true,
        // What is kept is what does not move.
        ChosenTo::Choose | ChosenTo::Keep | ChosenTo::Tap | ChosenTo::Untap | ChosenTo::Reveal | ChosenTo::Vote | ChosenTo::ApplyFirst | ChosenTo::AssignDamage => false,
    }
}

impl cantrip_api::Game for Cx<'_> {
    fn ask(&mut self, player: PlayerId, mut kind: RequestKind) -> Result<Answer, Suspend> {
        // What a player searching their library is asked to find: who leaves the game at this question leaves before it says what
        // becomes of the cards, which may have been theirs to decide (CR 800.4a).
        if !self.g.takeback.searching.is_empty() {
            self.concessions_here();
            searching::told(self, player, &mut kind);
        }
        match self.as_allowed(player, kind) {
            Ok(kind) => {
                // A choice made as one of several players in turn is published (CR 101.4b).
                self.ask_told(player, kind).map_err(|_| Suspend)
            }
            Err(answer) => Ok(answer),
        }
    }

    fn can_sacrifice(&self, player: PlayerId, permanent: ObjectId) -> bool {
        ops::sacrificeable(self, player, permanent)
    }

    fn can_exile(&self, object: ObjectId) -> bool {
        ops::exilable(self, object)
    }

    fn can_get_counters(&self, player: PlayerId, kind: PlayerCounter) -> bool {
        !static_rules::player_counters_banned(self, self.cards(), player, kind)
    }

    fn can_attach(&self, attachment: ObjectId, host: ObjectId) -> bool {
        ops::attachable(self, attachment, host)
    }

    fn can_attach_to_player(&self, aura: ObjectId, player: PlayerId) -> bool {
        self.chars(aura).has_subtype(Subtype::Aura) && crate::attach::player_allows(self, aura, player)
    }

    fn stage(&self) -> u16 {
        self.g.state.agenda[self.frame].stage
    }

    fn staged_answer(&self) -> Option<Answer> {
        let frame = &self.g.state.agenda[self.frame];
        if frame.staged { frame.answers.first().map(|(_, answer)| answer.clone()) } else { None }
    }

    fn scratch(&self) -> [u32; 4] {
        self.g.state.agenda[self.frame].scratch
    }

    fn set_scratch(&mut self, scratch: [u32; 4]) {
        let at = self.frame;
        self.g.state.update_frame(at, |f| f.scratch = scratch);
    }

    fn still_in_game(&mut self, player: PlayerId) -> bool {
        // A concession at this point of the run is made at the question it was made at (`ask_core`), not at a step that comes
        // before it (CR 104.3a).
        self.reached = Some(player);
        !self.g.state.player(player).lost
    }

    fn choosing_in_turn(&mut self, told: ChoicesTold, steps: &mut dyn FnMut(&mut dyn cantrip_api::Game) -> Result<(), Suspend>) -> Result<(), Suspend> {
        let was = self.g.choices_announced.replace(Telling { told, kept: Vec::new(), secret: Vec::new() });
        let done = steps(self);
        let telling = std::mem::replace(&mut self.g.choices_announced, was);
        // What was chosen in secret is revealed, now that nobody is left to choose. Steps that stopped at a question tell nothing:
        // they are done again, from the start, with its answer.
        if done.is_ok() {
            for chose in telling.into_iter().flat_map(|t| t.kept) {
                self.record_only(chose);
            }
        }
        done
    }

    fn ask_then(&mut self, next: u16, player: PlayerId, kind: RequestKind) -> Suspend {
        // A question the rules let be asked only in part, or not at all (`as_allowed`): the run goes on at the next stage with
        // the answer they give.
        let kind = match self.as_allowed(player, kind) {
            Ok(kind) => kind,
            Err(answer) => {
                self.staged_unasked(next, answer);
                return Suspend;
            }
        };
        let words = self.asking_words(&kind, None);
        self.ask_staged(next, player, kind, words);
        Suspend
    }

    fn draw(&mut self, player: PlayerId, count: u32) {
        ops::draw_cards(self, player, count);
    }

    fn draw_with_receipt(&mut self, player: PlayerId, count: u32) -> Vec<ObjectId> {
        ops::draw_cards_with_receipt(self, player, count)
    }

    fn would_connive(&mut self, creature: ObjectId, count: u32) {
        replace::would_connive(self, creature, count);
    }

    fn would_explore(&mut self, creature: ObjectId) {
        replace::would_explore(self, creature);
    }

    fn would_learn(&mut self, player: PlayerId) -> bool {
        replace::would_learn(self, player)
    }

    fn scry_count(&mut self, player: PlayerId, count: u32) -> u32 {
        replace::scry_count(self, player, count)
    }

    fn gains_activated_abilities_of(&mut self, source: ObjectId, receiver: ObjectId, donor: ObjectId, as_any_color: Option<Mana>, duration: Duration) {
        let chars = self.chars(donor);
        let givers = std::cell::OnceCell::new();
        // Each with the object whose text it is, which its effect is from: one a text quotes names the object that text is of, though
        // another lent it to the donor (CR 201.5a).
        let given: Vec<(AbilityRef, ObjectId)> = chars
            .abilities()
            .enumerate()
            .filter(|&(_, ability)| matches!(self.cards().ability(ability), AbilityDef::Activated(def) if !def.special_action))
            .map(|(index, ability)| {
                let named = if ability.is_delayed() { activate::instance_nth(self, donor, &chars, index).granter } else { ObjectId::NONE };
                let by = || activate::granted_by(self, donor, Some(&chars), index, ability, &givers).map_or(donor, |by| by.object);
                (ability, if named == ObjectId::NONE { by() } else { named })
            })
            .collect();
        if given.is_empty() {
            return;
        }
        self.instruction(
            |cx| {
                for (ability, of) in given {
                    cx.begin_effect(of, receiver, EffectKind::AddAbility(ability), duration);
                }
                // The timestamp they took names them (`Acquired::stamp`).
                if let (Some(mana), Some(Some(gained))) = (as_any_color, cx.g.effect_scope) {
                    cx.begin_effect(source, receiver, EffectKind::SpendAsAnyColorToActivate { mana, gained }, duration);
                }
            },
            |_| true,
        );
    }

    fn begin_to_adapt(&mut self, permanent: ObjectId) -> bool {
        ops::begin_to_adapt(self, permanent)
    }

    fn discard(&mut self, card: ObjectId) {
        ops::discard(self, card);
    }

    fn cycle(&mut self, player: PlayerId, card: ObjectId) {
        ops::cycle(self, player, card);
    }

    fn discard_together(&mut self, cards: &[ObjectId]) -> Vec<ObjectId> {
        ops::discard_together(self, cards)
    }

    fn discard_paying(&mut self, cards: &[ObjectId], paying: &[ObjectId]) -> Vec<ObjectId> {
        ops::discard_paying(self, cards, paying)
    }

    fn discard_revealed(&mut self, cards: &[ObjectId]) -> Vec<ObjectId> {
        ops::discard_revealed(self, cards)
    }

    fn discard_at_random(&mut self, cards: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
        ops::discard_at_random(self, cards, revealed)
    }

    fn create_tokens_together(&mut self, tokens: &[(CardId, PlayerId)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_tokens_batch(self, tokens, false, None, &[]).map_err(|_| Suspend)
    }

    fn reached_event_limit(&self) -> bool {
        self.g.log.len() >= self.g.max_events
    }

    fn mill(&mut self, player: PlayerId, count: u32) -> Vec<ObjectId> {
        ops::mill(self, player, count)
    }

    fn mill_result(&mut self, player: PlayerId, count: u32) -> MillResult {
        ops::mill_result(self, player, count)
    }

    fn mill_together(&mut self, mills: &[(PlayerId, u32)]) -> MillResult {
        ops::mill_together(self, mills)
    }

    fn damage(&mut self, source: ObjectId, target: Target, amount: u32) -> u32 {
        ops::damage(self, source, target, amount, false)
    }

    fn damage_result(&mut self, source: ObjectId, target: Target, amount: u32) -> DamageResult {
        ops::damage_result(self, source, target, amount, false)
    }

    fn damage_together(&mut self, damage: &[(ObjectId, Target, u32)]) -> Vec<u32> {
        ops::damage_together(self, damage)
    }

    fn damage_together_unpreventable(&mut self, damage: &[(ObjectId, Target, u32)]) -> Vec<u32> {
        // CR 608.2c, 615.12: "The damage can't be prevented" modifies the damage the sentence before deals - one instruction, for
        // which alone damage can't be prevented (`ops::damage_can_be_prevented`).
        self.instruction(
            |cx| {
                let turn = cx.s().turn;
                cx.st().update_turn(|t| t.no_prevention_turn = t.number);
                let dealt = ops::damage_together(cx, damage);
                cx.st().update_turn(|t| t.no_prevention_turn = turn.no_prevention_turn);
                dealt
            },
            |_| true,
        )
    }

    fn damage_preventing(&mut self, source: ObjectId, target: Target, amount: u32, prevent: u32, card: CardId, index: u8) -> u32 {
        if prevent == 0 {
            return ops::damage(self, source, target, amount, false);
        }
        // CR 608.2c: "Prevent X of that damage" modifies the damage the sentence before deals - one instruction.
        self.instruction(
            |cx| {
                // A shield (CR 615.7) of damage from `source` to anyone: about no object, so it begins and lasts though
                // its source has left its zone and deals the damage as it last existed (CR 113.7a).
                let before = cx.s().effects.len();
                let kind = EffectKind::Prevention { card, index, to: Target::None, shield: Shield::Next(prevent) };
                cx.begin_effect(source, source, kind, Duration::EndOfTurn);
                let shield = cx.s().effects.get(before).map(|e| e.timestamp);
                let dealt = ops::damage(cx, source, target, amount, false);
                // What it has not used up is about no other damage (CR 608.2c): it ends with the event, which no duration
                // says. A shield used up has already ended (CR 615.7).
                cx.st().effects_retain(|e| Some(e.timestamp) != shield);
                dealt
            },
            |_| true,
        )
    }

    fn heal(&mut self, permanent: ObjectId) {
        ops::heal(self, permanent)
    }

    fn each_opponent_loses_life(&mut self, player: PlayerId, amount: i32) -> i32 {
        ops::each_opponent_loses_life(self, player, amount)
    }

    fn destroy_all(&mut self, permanents: &[ObjectId]) -> LeftBattlefield {
        let objects = ops::destroy_together(self, permanents, ZoneReason::Destroy);
        self.left_battlefield(objects)
    }

    fn destroy_all_no_regen(&mut self, permanents: &[ObjectId]) -> LeftBattlefield {
        let objects = ops::destroy_together(self, permanents, ZoneReason::DestroyNoRegen);
        self.left_battlefield(objects)
    }

    fn sacrifice(&mut self, player: PlayerId, permanents: &[ObjectId]) -> LeftBattlefield {
        let objects = ops::sacrifice(self, player, permanents);
        self.left_battlefield(objects)
    }

    fn sacrifice_as_enters(&mut self, entering: &Entering, player: PlayerId, permanents: &[ObjectId]) -> LeftBattlefield {
        self.entry_sacrifice(entering, player, permanents, false)
    }

    fn devour_as_enters(&mut self, entering: &Entering, player: PlayerId, permanents: &[ObjectId]) -> LeftBattlefield {
        self.entry_sacrifice(entering, player, permanents, true)
    }

    fn chars_as_enters(&mut self, entering: &Entering) -> Chars {
        ops::as_it_would_exist(self, entering).chars
    }

    fn exchange_text_as_enters(&mut self, entering: &mut Entering, other: ObjectId) {
        ops::exchange_text_as_enters(self, entering, other);
    }

    fn exchange_text_boxes(&mut self, source: ObjectId, a: ObjectId, b: ObjectId, duration: Duration) -> bool {
        ops::exchange_text_boxes(self, source, a, b, duration)
    }

    fn sacrifice_each(&mut self, sacrifices: &[(PlayerId, ObjectId)]) -> LeftBattlefield {
        let objects = ops::sacrifice_each(self, sacrifices);
        self.left_battlefield(objects)
    }

    fn return_to_hand(&mut self, objects: &[ObjectId]) -> Vec<ObjectId> {
        ops::return_to_hand(self, objects)
    }

    fn return_to_hand_revealed(&mut self, cards: &[ObjectId]) -> Vec<ObjectId> {
        ops::return_to_hand_as(self, cards, true)
    }

    fn bring_into_hand(&mut self, cards: &[ObjectId]) -> Vec<ObjectId> {
        ops::bring_into_hand(self, cards)
    }

    fn bring_into_hand_revealed(&mut self, cards: &[ObjectId]) -> Vec<ObjectId> {
        ops::bring_into_hand_as(self, cards, true)
    }

    fn put_into_library(&mut self, objects: &[ObjectId], place: LibraryPlace) -> Vec<ObjectId> {
        ops::put_into_library(self, objects, place)
    }

    fn exile_all(&mut self, objects: &[ObjectId]) -> Vec<ObjectId> {
        ops::exile_all(self, objects)
    }

    fn put_into_graveyard(&mut self, objects: &[ObjectId]) -> Vec<ObjectId> {
        ops::put_into_graveyard(self, objects)
    }

    fn move_to(&mut self, object: ObjectId, to: Zone) -> ObjectId {
        // A phased-out permanent can't be affected by anything (CR 702.26b).
        if self.g.state.obj(object).zone.is(ZoneKind::PhasedOut) {
            return object;
        }
        if to.is(ZoneKind::Exile) && !ops::exilable(self, object) {
            return object;
        }
        ops::move_to(self, object, to)
    }

    fn exile_with(&mut self, cards: &[ObjectId], by: Linked, until_leaves: bool) -> Vec<ObjectId> {
        ops::exile_with(self, cards, by, until_leaves)
    }

    fn exile_with_by(&mut self, player: PlayerId, cards: &[ObjectId], by: Linked) -> Vec<ObjectId> {
        ops::exile_with_by(self, player, cards, by)
    }

    fn link_exiled(&mut self, cards: &[ObjectId], by: Linked) {
        ops::link_exiled(self, cards, by);
    }

    fn exile_face_down(&mut self, cards: &[ObjectId], by: Option<Linked>) -> Vec<ObjectId> {
        ops::exile_face_down(self, cards, by)
    }

    fn encode(&mut self, card: ObjectId, creature: ObjectId) -> Option<ObjectId> {
        ops::encode(self, card, creature)
    }

    fn look_at(&mut self, player: PlayerId, cards: &[ObjectId]) {
        ops::look_at(self, player, cards);
    }

    fn controller_may_look(&mut self, cards: &[ObjectId]) {
        ops::controller_may_look(self, cards);
    }

    fn turn_exiled_face_up(&mut self, cards: &[ObjectId]) {
        ops::turn_exiled_face_up(self, cards);
    }

    fn put_onto_battlefield_face_down(&mut self, object: ObjectId, controller: PlayerId, how: FaceDown, tapped: bool) -> Result<Option<ObjectId>, Suspend> {
        ops::put_onto_battlefield_face_down(self, object, controller, how, tapped).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_face_down_as(&mut self, object: ObjectId, controller: PlayerId, values: CardId) -> Result<Option<ObjectId>, Suspend> {
        ops::put_onto_battlefield_face_down_as(self, object, controller, values).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_face_down_as(&mut self, objects: &[(ObjectId, PlayerId)], values: CardId) -> Result<Vec<Option<ObjectId>>, Suspend> {
        ops::put_all_face_down_listed(self, objects, values).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_face_down_as_tapped(&mut self, objects: &[(ObjectId, PlayerId)], values: CardId) -> Result<Vec<Option<ObjectId>>, Suspend> {
        ops::put_all_face_down_listed_tapped(self, objects, values).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_face_down(&mut self, objects: &[ObjectId], controller: PlayerId, how: FaceDown, tapped: bool) -> Result<Vec<Option<ObjectId>>, Suspend> {
        ops::put_all_onto_battlefield_face_down(self, objects, controller, how, tapped).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_face_down_under(&mut self, objects: &[(ObjectId, PlayerId)], how: FaceDown) -> Result<Vec<Option<ObjectId>>, Suspend> {
        ops::put_all_onto_battlefield_face_down_under(self, objects, how, false).map_err(|_| Suspend)
    }

    fn turn_face_up(&mut self, permanent: ObjectId, player: PlayerId) {
        ops::turn_face_up(self, permanent, player);
    }

    fn turn_face_down(&mut self, permanents: &[ObjectId], values: CardId) -> Vec<ObjectId> {
        ops::turn_face_down(self, permanents, values)
    }

    fn turn_face_up_as(&mut self, permanent: ObjectId, player: PlayerId, megamorph: bool, x: u32) {
        ops::turn_face_up_as(self, permanent, player, megamorph, x);
    }

    fn phase_out(&mut self, permanents: &[ObjectId]) {
        self.instruction(|cx| phasing::phase_out(cx, permanents, None, false), |_| true);
    }

    fn phase_in_and_out(&mut self, coming: &[ObjectId], going: &[ObjectId]) {
        phasing::phase_in_and_out(self, coming, going);
    }

    fn phase_out_until_leaves(&mut self, permanent: ObjectId, source: ObjectId, tapped: bool) {
        self.instruction(|cx| phasing::phase_out(cx, &[permanent], Some(source), tapped), |_| true);
    }

    fn phase_out_all_until_leaves(&mut self, permanents: &[ObjectId], source: ObjectId) -> Vec<ObjectId> {
        phasing::phase_out_all_until_leaves(self, permanents, source)
    }

    fn unlock_door(&mut self, permanent: ObjectId, door: u8, player: PlayerId) {
        ops::unlock_door(self, permanent, door, player);
    }

    fn lock_door(&mut self, permanent: ObjectId, door: u8) {
        ops::lock_door(self, permanent, door);
    }

    fn remember_chosen_name(&mut self, by: Linked, name: CardId) {
        ops::remember_chosen(self, by, cantrip_state::Kept::Name(name));
    }

    fn remember_another_chosen_name(&mut self, by: Linked, name: CardId) {
        ops::remember_chosen(self, by, cantrip_state::Kept::another_name(name));
    }

    fn remember_chosen(&mut self, by: Linked, value: ChosenValue) {
        let value = match value {
            ChosenValue::Color(color) => cantrip_state::Kept::Color(color),
            ChosenValue::Number(number) => cantrip_state::Kept::Number(number),
            ChosenValue::Name(name) => cantrip_state::Kept::Name(name),
            ChosenValue::Subtype(subtype) => cantrip_state::Kept::Subtype(subtype),
            ChosenValue::Option(option) => cantrip_state::Kept::Option(option),
        };
        ops::remember_chosen(self, by, value);
    }

    fn remember_chosen_object(&mut self, by: Linked, object: ObjectId) {
        ops::remember_chosen(self, by, cantrip_state::Kept::Object(object));
    }

    fn remember_chosen_player(&mut self, by: Linked, player: PlayerId) {
        ops::remember_chosen(self, by, cantrip_state::Kept::Player(player));
    }

    fn remember_secret_subtype(&mut self, by: Linked, subtype: Subtype, among: [Subtype; 3], player: PlayerId) {
        ops::remember_chosen(self, by, cantrip_state::Kept::secret_subtype(subtype, among, player));
    }

    fn remember_secret_player(&mut self, by: Linked, chosen: PlayerId, player: PlayerId) {
        ops::remember_chosen(self, by, cantrip_state::Kept::SecretPlayer(chosen, player));
    }

    fn move_together(&mut self, moves: &[(ObjectId, Zone)], reason: MoveReason) -> Vec<ObjectId> {
        let moves: Vec<ops::Moving> =
            moves.iter().filter(|&&(id, to)| !to.is(ZoneKind::Exile) || ops::exilable(self, id)).map(|&(id, to)| ops::Moving::to(id, to)).collect();
        ops::move_together(self, &moves, reason.into())
    }

    fn move_together_revealed(&mut self, moves: &[(ObjectId, Zone)], reason: MoveReason) -> Vec<ObjectId> {
        let moves: Vec<ops::Moving> = moves.iter().map(|&(id, to)| ops::Moving { revealed: true, ..ops::Moving::to(id, to) }).collect();
        ops::move_together(self, &moves, reason.into())
    }

    fn put_onto_battlefield(&mut self, object: ObjectId, controller: PlayerId, tapped: bool) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield(self, &[(object, controller, tapped)], ZoneReason::Other)
            .map(|v| v.first().copied().unwrap_or(object))
            .map_err(|_| Suspend)
    }

    fn put_onto_battlefield_by(&mut self, object: ObjectId, controller: PlayerId, tapped: bool, by: PlayerId) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield_by(self, &[(object, controller, tapped, by)], &[])
            .map(|v| v.first().copied().unwrap_or(object)).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_by(&mut self, objects: &[(ObjectId, PlayerId, bool, PlayerId)], counters: &[(CounterKind, i32)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::put_onto_battlefield_by(self, objects, counters).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_and_into_hand(
        &mut self,
        onto: &[(ObjectId, PlayerId, bool, PlayerId)],
        into_hand: &[ObjectId],
        reason: MoveReason,
        revealed: bool,
    ) -> Result<Vec<ObjectId>, Suspend> {
        ops::put_onto_battlefield_and_into_hand(self, onto, into_hand, reason.into(), revealed).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_attacking(&mut self, object: ObjectId, controller: PlayerId, defender: Target, counters: &[(CounterKind, i32)]) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield_attacking(self, object, controller, defender, counters).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_untapped_and_attacking(&mut self, object: ObjectId, controller: PlayerId, defender: Target) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield_untapped_and_attacking(self, object, controller, defender).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_attacking(&mut self, objects: &[(ObjectId, Target)], controller: PlayerId) -> Result<Vec<ObjectId>, Suspend> {
        ops::put_all_onto_battlefield_attacking(self, objects, controller, &[]).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_with_aura(&mut self, object: ObjectId, controller: PlayerId, aura: ObjectId, tapped: bool) -> Result<ObjectId, Suspend> {
        let new = self.put_onto_battlefield(object, controller, tapped)?;
        if new != object && live(&self.g.state, aura) && self.g.state.obj(aura).zone.is(ZoneKind::Battlefield) {
            self.g.state.update_obj(new, |o| o.entered_with = Some(aura));
            ops::attach(self, aura, new);
        }
        Ok(new)
    }

    fn put_onto_battlefield_as(&mut self, object: ObjectId, controller: PlayerId, item: &StackItem, what: &'static EntersAs) -> Result<Option<ObjectId>, Suspend> {
        let becomes = Becomes { what, card: item.ability.card, words: self.words(item.object) };
        ops::put_onto_battlefield_becoming(self, object, controller, becomes).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_becoming(&mut self, objects: &[(ObjectId, PlayerId)], item: &StackItem, what: &'static EntersAs, counters: &[(CounterKind, i32)]) -> Result<Vec<ObjectId>, Suspend> {
        let becomes = Becomes { what, card: item.ability.card, words: self.words(item.object) };
        let all: Vec<(ObjectId, PlayerId, bool)> = objects.iter().map(|&(id, p)| (id, p, what.tapped)).collect();
        ops::put_onto_battlefield_becoming_all(self, &all, counters, becomes).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_attached(&mut self, object: ObjectId, controller: PlayerId, host: ObjectId) -> Result<Option<ObjectId>, Suspend> {
        ops::put_onto_battlefield_attached(self, object, controller, host).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_attached_and_into_hand(
        &mut self,
        object: ObjectId,
        controller: PlayerId,
        host: ObjectId,
        into_hand: ObjectId,
    ) -> Result<Option<ObjectId>, Suspend> {
        ops::put_onto_battlefield_attached_and_into_hand(self, object, controller, host, into_hand).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_attached_to_player(&mut self, object: ObjectId, controller: PlayerId, player: PlayerId) -> Result<Option<ObjectId>, Suspend> {
        ops::put_onto_battlefield_attached_to_player(self, object, controller, player).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_transformed_attached(&mut self, object: ObjectId, controller: PlayerId, host: Target) -> Result<Option<ObjectId>, Suspend> {
        ops::put_onto_battlefield_transformed_attached(self, object, controller, host).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_attached(&mut self, objects: &[(ObjectId, PlayerId, ObjectId)]) -> Result<Vec<Option<ObjectId>>, Suspend> {
        ops::put_all_onto_battlefield_attached(self, objects).map_err(|_| Suspend)
    }

    fn could_enter_attached(&mut self, object: ObjectId, controller: PlayerId, host: ObjectId) -> bool {
        ops::could_enter_attached(self, object, controller, host)
    }

    fn could_enchant(&mut self, aura: ObjectId, controller: PlayerId, host: ObjectId) -> bool {
        ops::could_enchant(self, aura, controller, host)
    }

    fn could_enter(&mut self, object: ObjectId, controller: PlayerId) -> bool {
        ops::could_enter(self, object, controller)
    }

    fn could_enter_face_down(&mut self, object: ObjectId, controller: PlayerId, values: CardId) -> bool {
        ops::could_enter_face_down(self, object, controller, values)
    }

    fn sacrifice_and_return(&mut self, player: PlayerId, sacrificed: &[ObjectId], returned: &[(ObjectId, PlayerId)]) -> Result<(), Suspend> {
        ops::sacrifice_and_return(self, player, sacrificed, returned).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_as(&mut self, objects: &[(ObjectId, PlayerId, bool)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::put_onto_battlefield(self, objects, ZoneReason::Other).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_with_counters(&mut self, objects: &[(ObjectId, PlayerId, bool)], counters: &[(CounterKind, i32)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::put_onto_battlefield_with(self, objects, ZoneReason::Other, counters).map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield(&mut self, objects: &[(ObjectId, PlayerId)]) -> Result<Vec<ObjectId>, Suspend> {
        let all: Vec<(ObjectId, PlayerId, bool)> = objects.iter().map(|&(id, p)| (id, p, false)).collect();
        ops::put_onto_battlefield(self, &all, ZoneReason::Other).map_err(|_| Suspend)
    }

    fn counters_banned(&self, object: ObjectId, controller: PlayerId, kind: CounterKind) -> bool {
        static_rules::counters_banned(self, self.cards(), object, controller, kind)
    }

    fn can_remove_counters(&self, object: ObjectId, kind: CounterKind) -> bool {
        counters::removable(self, object, kind)
    }

    fn cant_draw(&self, player: PlayerId, n: u32) -> bool {
        static_rules::cant_draw(self, self.cards(), player, n)
    }

    fn cant_gain_control(&self, player: PlayerId, permanent: ObjectId) -> bool {
        static_rules::cant_gain_control(self, self.cards(), permanent, player)
    }

    fn put_onto_battlefield_with_counters(&mut self, object: ObjectId, controller: PlayerId, tapped: bool, counters: &[(CounterKind, i32)]) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield_with(self, &[(object, controller, tapped)], ZoneReason::Other, counters)
            .map(|v| v.first().copied().unwrap_or(object))
            .map_err(|_| Suspend)
    }

    fn put_onto_battlefield_with_counters_if(&mut self, item: &StackItem, object: ObjectId, controller: PlayerId, tapped: bool, counters: CountersIf) -> Result<ObjectId, Suspend> {
        let words = self.words(item.object);
        ops::put_onto_battlefield_with_counters_if(self, &[(object, controller, tapped)], counters, words)
            .map(|v| v.first().copied().unwrap_or(object))
            .map_err(|_| Suspend)
    }

    fn put_all_onto_battlefield_with_counters_if(&mut self, item: &StackItem, objects: &[(ObjectId, PlayerId, bool)], counters: CountersIf) -> Result<Vec<ObjectId>, Suspend> {
        let words = self.words(item.object);
        ops::put_onto_battlefield_with_counters_if(self, objects, counters, words).map_err(|_| Suspend)
    }

    fn create_tokens_with_counters(&mut self, def: CardId, controller: PlayerId, count: u32, tapped: bool, counters: &[(CounterKind, i32)], words: Words) -> Result<Vec<ObjectId>, Suspend> {
        let tokens = vec![(def, controller); ops::tokens_asked(count)];
        ops::create_tokens_worded(self, &tokens, tapped, None, counters, words, None, None).map_err(|_| Suspend)
    }

    fn create_token_copies(&mut self, of: ObjectId, controller: PlayerId, count: u32) -> Result<Vec<ObjectId>, Suspend> {
        let values = self.copiable_values(of);
        ops::create_token_copies(self, values, controller, count).map_err(|_| Suspend)
    }

    fn create_token_copies_of(&mut self, values: Copiable, controller: PlayerId, count: u32) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies(self, values, controller, count).map_err(|_| Suspend)
    }

    fn create_token_copies_together(&mut self, copies: &[(Copiable, PlayerId)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_together(self, copies).map_err(|_| Suspend)
    }

    fn create_token_copies_for_each(&mut self, copies: &[(Copiable, PlayerId)]) -> Result<Vec<(ObjectId, Option<usize>)>, Suspend> {
        ops::create_token_copies_for_each(self, copies).map_err(|_| Suspend)
    }

    fn create_tapped_token_copies_together(&mut self, copies: &[(Copiable, PlayerId)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_together_tapped(self, copies, true).map_err(|_| Suspend)
    }

    fn create_token_copies_tapped(&mut self, values: Copiable, controller: PlayerId, count: u32, tapped: bool) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_tapped(self, values, controller, count, tapped).map_err(|_| Suspend)
    }

    fn create_token_copies_attached(&mut self, copies: &[(Copiable, PlayerId, ObjectId)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_attached(self, copies).map_err(|_| Suspend)
    }

    fn create_token_copies_with_counters(&mut self, values: Copiable, controller: PlayerId, count: u32, counters: &[(CounterKind, i32)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_with_counters(self, values, controller, count, counters).map_err(|_| Suspend)
    }

    fn create_token_copies_attacking(&mut self, values: Copiable, controller: PlayerId, count: u32, tapped: bool, defender: Option<Target>) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_attacking(self, values, controller, count, tapped, defender).map_err(|_| Suspend)
    }

    fn set_attack_target(&mut self, attacker: ObjectId, defender: Target) {
        self.instruction(|cx| ops::set_attack_target(cx, attacker, defender), |_| true);
    }

    fn enter_combat_attacking(&mut self, creature: ObjectId, defender: Target) {
        if self.s().attackers.iter().any(|a| a.id == creature) {
            return;
        }
        self.instruction(|cx| ops::enter_attacking(cx, &[creature], defender), |_| true);
    }

    fn create_token_copies_attacking_each(&mut self, copies: &[(Copiable, EntersAttacking)], controller: PlayerId, tapped: bool) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_attacking_each(self, copies, controller, tapped).map_err(|_| Suspend)
    }

    fn create_token_copies_blocking(&mut self, copies: &[(Copiable, ObjectId)], controller: PlayerId) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_token_copies_blocking(self, copies, controller).map_err(|_| Suspend)
    }

    fn become_blocked(&mut self, attacker: ObjectId) {
        ops::set_blocked(self, attacker, true);
    }

    fn remove_from_combat(&mut self, permanent: ObjectId) {
        let before = self.s().mark();
        ops::remove_from_combat(self, &[permanent]);
        if self.s().mark() != before {
            self.state_changed();
        }
    }

    fn become_unblocked(&mut self, attacker: ObjectId) {
        ops::set_blocked(self, attacker, false);
    }

    fn change_blocks(&mut self, remove_from_combat: &[ObjectId], ending: &[(ObjectId, ObjectId)], starting: &[(ObjectId, ObjectId)]) {
        combat_changes::change_blocks(self, remove_from_combat, ending, starting);
    }

    fn block_reassignment_allowed(&self, ending: &[(ObjectId, ObjectId)], starting: &[(ObjectId, ObjectId)]) -> bool {
        turn::block_reassignment_allowed(self, ending, starting)
    }

    fn put_onto_battlefield_transformed(&mut self, object: ObjectId, controller: PlayerId, tapped: bool) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield_as(self, object, controller, tapped, true, ZoneReason::Other, &[]).map_err(|_| Suspend)
    }

    fn put_onto_battlefield_transformed_with_counters(&mut self, object: ObjectId, controller: PlayerId, tapped: bool, counters: &[(CounterKind, i32)]) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield_as(self, object, controller, tapped, true, ZoneReason::Other, counters).map_err(|_| Suspend)
    }

    fn meld(&mut self, first: ObjectId, second: ObjectId, controller: PlayerId) -> Result<Option<ObjectId>, Suspend> {
        ops::meld(self, first, second, controller).map_err(|_| Suspend)
    }

    fn meld_attacking(&mut self, first: ObjectId, second: ObjectId, controller: PlayerId, defender: Target) -> Result<Option<ObjectId>, Suspend> {
        ops::meld_attacking(self, first, second, controller, defender).map_err(|_| Suspend)
    }

    fn flip(&mut self, permanent: ObjectId) {
        ops::flip(self, permanent);
    }

    fn put_onto_battlefield_flipped(&mut self, object: ObjectId, controller: PlayerId) -> Result<ObjectId, Suspend> {
        ops::put_onto_battlefield_flipped(self, object, controller).map_err(|_| Suspend)
    }

    fn transform(&mut self, permanent: ObjectId) -> Result<(), Suspend> {
        ops::transform(self, permanent, None).map_err(|_| Suspend)
    }

    fn transform_by(&mut self, permanent: ObjectId, item: &StackItem) -> Result<(), Suspend> {
        ops::transform(self, permanent, Some(item)).map_err(|_| Suspend)
    }

    fn convert(&mut self, permanent: ObjectId) -> Result<bool, Suspend> {
        ops::convert(self, permanent).map_err(|_| Suspend)
    }

    fn create_emblem(&mut self, def: CardId, player: PlayerId) -> Option<ObjectId> {
        ops::create_emblem(self, def, player, None, None)
    }

    fn create_emblem_choosing_subtype(&mut self, def: CardId, player: PlayerId, subtype: Subtype) -> Option<ObjectId> {
        ops::create_emblem(self, def, player, Some(subtype), None)
    }

    fn create_emblem_made_by(&mut self, def: CardId, player: PlayerId, by: Linked) -> Option<ObjectId> {
        ops::create_emblem(self, def, player, None, Some(by))
    }

    fn create_tokens(&mut self, def: CardId, controller: PlayerId, count: u32, tapped: bool) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_tokens(self, def, controller, count, tapped).map_err(|_| Suspend)
    }

    fn copy_spell(&mut self, spell: ObjectId, copier: PlayerId, new_targets: bool) -> Result<Option<ObjectId>, Suspend> {
        ops::copy_spell(self, spell, copier, new_targets).map_err(|_| Suspend)
    }

    fn copy_spell_times(&mut self, spell: ObjectId, copier: PlayerId, new_targets: bool, times: u32) -> Result<Vec<ObjectId>, Suspend> {
        ops::copy_spell_times(self, spell, copier, new_targets, times).map_err(|_| Suspend)
    }

    fn copy_spells_times(&mut self, spells: &[ObjectId], copier: PlayerId, new_targets: bool, times: u32) -> Result<Vec<ObjectId>, Suspend> {
        ops::copy_spells_times(self, spells, copier, new_targets, times).map_err(|_| Suspend)
    }

    fn copy_spell_as(&mut self, spell: ObjectId, copier: PlayerId, new_targets: bool, values: Copiable) -> Result<Option<ObjectId>, Suspend> {
        ops::copy_spell_as(self, spell, copier, new_targets, Some(values)).map_err(|_| Suspend)
    }

    fn copy_spell_targeting(&mut self, spell: ObjectId, copier: PlayerId, to: Target) -> Result<Option<ObjectId>, Suspend> {
        ops::copy_spell_targeting(self, spell, copier, to).map_err(|_| Suspend)
    }

    fn copy_ability(&mut self, ability: Target, copier: PlayerId, new_targets: bool) -> Result<Option<u32>, Suspend> {
        ops::copy_ability(self, ability, copier, new_targets).map_err(|_| Suspend)
    }

    fn double_x(&mut self, spell: ObjectId) {
        ops::double_x(self, spell)
    }

    fn set_x(&mut self, of: Target, x: u32) {
        ops::set_x(self, of, x)
    }

    fn copy_targeting_each(&mut self, of: Target, copier: PlayerId, to: &[Target]) -> Result<(), Suspend> {
        ops::copy_targeting_each(self, of, copier, to).map_err(|_| Suspend)
    }

    fn delayed_trigger_about(&mut self, when: DelayedWhen, source: ObjectId, controller: PlayerId, ability: AbilityRef, objects: &[ObjectId]) {
        let members = self.g.state.members_push(objects);
        let since = self.g.log.len() as u32;
        let acquired = self.resolving_acquired(source);
        // The creating text's words as it is now (CR 603.7, 113.7a): a resolving ability's as it was put on the stack.
        let words = Some(Query::words(&*self, source));
        self.g.state.delayed_push(cantrip_state::Delayed { when, source, controller, ability, subject: Target::None, members, since, acquired, words, unless: None, chosen: None });
    }

    fn delayed_trigger(&mut self, when: DelayedWhen, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target) {
        self.delayed(when, source, controller, ability, subject, None);
    }

    fn delayed_trigger_carrying(&mut self, when: DelayedWhen, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target, chosen: ChosenValue) {
        self.delayed(when, source, controller, ability, subject, Some(chosen));
    }

    fn delayed_trigger_unless(&mut self, when: DelayedWhen, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target, payer: PlayerId, action: AbilityRef, until: Duration) {
        // The effect that allows the action first (CR 116.2c), for the player who may take it; the delayed ability names it
        // by its timestamp, which no other effect has.
        let timestamp = self.g.state.timestamp();
        let kind = EffectKind::PlayerSpecialAction { ability: action, about: Target::None, timing: SpecialActionTiming::Priority };
        let words = self.granting_words(source, kind);
        self.g.state.effect_push(ContinuousEffect { source, controller: payer, timestamp, affected: source, kind, duration: until, words });
        self.state_changed();
        let since = self.g.log.len() as u32;
        let acquired = self.resolving_acquired(source);
        let words = Some(Query::words(&*self, source));
        let members = cantrip_state::Span::default();
        self.g.state.delayed_push(cantrip_state::Delayed { when, source, controller, ability, subject, members, since, acquired, words, unless: Some(timestamp), chosen: None });
    }

    fn delayed_trigger_with(&mut self, when: DelayedWhen, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target, objects: &[ObjectId]) {
        assert!(!when.is_event() || when.watching(), "combined delayed captures require a step trigger, or one watching its subject");
        let members = self.g.state.members_push(objects);
        let since = self.g.log.len() as u32;
        let acquired = self.resolving_acquired(source);
        let words = Some(Query::words(&*self, source));
        self.g.state.delayed_push(cantrip_state::Delayed { when, source, controller, ability, subject, members, since, acquired, words, unless: None, chosen: None });
    }

    fn reflexive_trigger(&mut self, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target) {
        self.reflexive(source, controller, ability, subject, None, &[]);
    }

    fn reflexive_trigger_counted(&mut self, source: ObjectId, controller: PlayerId, ability: AbilityRef, subject: Target, count: u32) {
        self.reflexive(source, controller, ability, subject, Some(count), &[]);
    }

    fn reflexive_trigger_about(&mut self, source: ObjectId, controller: PlayerId, ability: AbilityRef, objects: &[ObjectId]) {
        self.reflexive(source, controller, ability, Target::None, None, objects);
    }

    fn exile_on_leave(&mut self, permanent: ObjectId) {
        self.g.state.update_obj(permanent, |o| o.exile_on_leave = true);
    }

    fn shuffle(&mut self, player: PlayerId) {
        turn::shuffle_library(self, player);
    }

    fn roll_and_keep_highest(&mut self, player: PlayerId, sides: u32, dice: u32, modifier: i32) -> Roll {
        debug_assert!(dice > 0, "an effect that rolls no dice rolls nothing");
        let natural = self.highest_rolled(player, sides, dice);
        let natural = self.rerolled(player, sides, vec![natural])[0];
        let result = self.modified_result(player, natural as i32 + modifier);
        let roll = Roll { natural, result };
        self.record_rolls(sides, &[(player, roll)]);
        roll
    }

    fn roll_dice(&mut self, player: PlayerId, sides: u32, dice: u32) -> Vec<Roll> {
        if dice == 0 {
            return Vec::new();
        }
        let shown = self.natural_results(player, sides, dice as usize);
        let naturals = self.rerolled(player, sides, shown);
        // Every die is known before one is changed; otherwise the rolls recorded below say it all.
        if dice > 1 && !static_rules::roll_modifiers(self, self.cards(), player).is_empty() {
            for &natural in &naturals {
                self.tell_die(player, natural as i32);
            }
        }
        let rolls: Vec<Roll> = naturals.into_iter().map(|natural| Roll { natural, result: self.modified_result(player, natural as i32) }).collect();
        let rolled: Vec<(PlayerId, Roll)> = rolls.iter().map(|&roll| (player, roll)).collect();
        self.record_rolls(sides, &rolled);
        rolls
    }

    fn roll_die_each(&mut self, players: &[PlayerId], sides: u32) -> Vec<Roll> {
        let naturals = self.natural_result_each(players, sides);
        // Told only where someone may still change their own: otherwise the rolls recorded below say it all.
        let decided = players.iter().any(|&player| {
            !static_rules::rerolls(self, self.cards(), player).is_empty() || !static_rules::roll_modifiers(self, self.cards(), player).is_empty()
        });
        if decided {
            for (&player, &natural) in players.iter().zip(&naturals) {
                self.tell_die(player, natural as i32);
            }
        }
        let mut rolls = Vec::with_capacity(players.len());
        for (&player, &shown) in players.iter().zip(&naturals) {
            let natural = self.rerolled(player, sides, vec![shown])[0];
            let result = self.modified_result(player, natural as i32);
            if result != shown as i32 {
                self.tell_die(player, result);
            }
            rolls.push((player, Roll { natural, result }));
        }
        self.record_rolls(sides, &rolls);
        rolls.into_iter().map(|(_, roll)| roll).collect()
    }

    fn choose_at_random(&mut self, count: usize) -> usize {
        if count <= 1 {
            return 0;
        }
        let index = if count <= 20 { self.roll_face(count as u32) as usize - 1 } else { self.random_below(count as u32) as usize };
        self.emit(Event::ChosenAtRandom { count: count_u32(count), index: count_u32(index) });
        index
    }

    fn flip_coins(&mut self, player: PlayerId, n: u32) -> Vec<bool> {
        self.flip_together(player, n, |won| if won { CoinFlip::Won } else { CoinFlip::Lost }).into_iter().map(CoinFlip::won).collect()
    }

    fn flip_coins_for_heads(&mut self, player: PlayerId, n: u32) -> Vec<bool> {
        self.flip_together(player, n, |heads| if heads { CoinFlip::Heads } else { CoinFlip::Tails }).into_iter().map(CoinFlip::heads).collect()
    }

    fn random(&mut self, bound: u32) -> u32 {
        if bound <= 1 {
            return 0;
        }
        self.random_below(bound)
    }

    fn place_in_library(&mut self, card: ObjectId, from_top: usize) {
        let zone = self.g.state.obj(card).zone;
        if !zone.is(ZoneKind::Library) || !self.g.state.zone_remove(zone, card) {
            return;
        }
        let at = from_top.min(self.g.state.zone(zone).len());
        self.g.state.zone_insert(zone, at, card);
    }

    fn become_prepared(&mut self, permanent: ObjectId) {
        ops::become_prepared(self, permanent);
    }

    fn become_unprepared(&mut self, permanent: ObjectId) {
        ops::become_unprepared(self, permanent);
    }

    fn set_class_level(&mut self, permanent: ObjectId, level: u8) {
        if !live(&self.g.state, permanent) || !self.g.state.obj(permanent).zone.is(ZoneKind::Battlefield) {
            return;
        }
        let was = self.g.state.obj(permanent).class_level.max(1);
        self.g.state.update_obj(permanent, |o| o.class_level = level);
        if level != was {
            self.emit(Event::ClassLevel { object: permanent, level });
        }
    }

    fn arrange_library(&mut self, player: PlayerId, top: &[ObjectId], bottom: &[ObjectId]) {
        ops::arrange_library(self, player, top, bottom);
    }

    fn bottom_in_random_order(&mut self, player: PlayerId, cards: &[ObjectId]) {
        ops::bottom_in_random_order(self, player, cards);
    }

    fn reorder_graveyard_at_random(&mut self, player: PlayerId) {
        ops::reorder_graveyard_at_random(self, player);
    }

    fn add_phases(&mut self, after: PhaseAnchor, phases: &[PhaseSpec]) -> Vec<u32> {
        turn::add_phases(self, after, phases)
    }

    fn add_end_step(&mut self) {
        self.g.state.update_turn(|t| t.extra_end_steps = t.extra_end_steps + 1);
    }

    fn add_upkeep_step(&mut self) {
        self.g.state.update_turn(|t| t.extra_upkeep_steps += 1);
    }

    fn end_the_turn(&mut self) -> Result<(), Suspend> {
        turn::end_the_turn(self).map_err(|_| Suspend)
    }

    fn end_the_combat_phase(&mut self) -> Result<(), Suspend> {
        turn::end_the_combat_phase(self).map_err(|_| Suspend)
    }

    fn restart_then(&mut self, next: u16, left_in_exile: &[ObjectId]) -> Suspend {
        restart::restart(self, next, left_in_exile);
        Suspend
    }

    fn lose_game(&mut self, player: PlayerId) {
        ops::lose_game(self, player);
    }

    fn lose_game_together(&mut self, players: &[PlayerId]) {
        ops::lose_game_together(self, players);
    }

    fn draw_game(&mut self) {
        ops::draw_game(self);
    }

    fn give_contract(&mut self, player: PlayerId, amount: u32) {
        // As experience (CR 122.6, 608.2).
        let by = self.doer();
        counters::put_on_player(self, player, counters::PlayerCounts { contract: amount, ..Default::default() }, by);
    }

    fn give_experience(&mut self, player: PlayerId, amount: u32) {
        // Counters the effect's controller puts on the player (CR 122.6, 608.2), a replacement of counters being put
        // applying (Vorinclex's "on a permanent or player").
        let by = self.doer();
        counters::put_on_player(self, player, counters::PlayerCounts { experience: amount, ..Default::default() }, by);
    }

    fn give_rad_together(&mut self, gifts: &[(PlayerId, u32)]) {
        // As experience: the effect's controller puts them (CR 122.6, 608.2), and what replaces counters being put on a
        // player, or says they can't get them, applies.
        let by = self.doer();
        counters::put_on_players(self, gifts.iter().map(|&(player, rad)| (player, counters::PlayerCounts { rad, ..Default::default() })), by);
    }

    fn give_player_counters(&mut self, player: PlayerId, counters: &[(PlayerCounter, u32)]) {
        // As experience, all the kinds in one placement.
        let by = self.doer();
        let mut counts = counters::PlayerCounts::default();
        for &(kind, n) in counters {
            *match kind {
                PlayerCounter::Poison => &mut counts.poison,
                PlayerCounter::Energy => &mut counts.energy,
                PlayerCounter::Experience => &mut counts.experience,
                PlayerCounter::Rad => &mut counts.rad,
                PlayerCounter::Contract => &mut counts.contract,
            } += n;
        }
        counters::put_on_player(self, player, counts, by);
    }

    fn remove_player_counters(&mut self, player: PlayerId, kind: PlayerCounter, amount: u32) -> u32 {
        counters::remove_from_player(self, player, kind, amount)
    }

    fn give_poison_together(&mut self, gifts: &[(PlayerId, u32)]) {
        // As rad counters.
        let by = self.doer();
        counters::put_on_players(self, gifts.iter().map(|&(player, poison)| (player, counters::PlayerCounts { poison, ..Default::default() })), by);
    }

    fn become_copy(&mut self, source: ObjectId, permanent: ObjectId, copied: Copiable, mut values: Copiable, duration: Duration) {
        // CR 113.11: a keyword the exceptions would give it that an effect says it can't have is a part of this effect that
        // doesn't apply, now or once that effect has ended. What it copies it copies, and layer 6 takes it (`layers::starting`).
        let given = Keywords(values.extra_keywords.0 & !copied.extra_keywords.0);
        if given.0 != 0 {
            values.extra_keywords = Keywords(values.extra_keywords.0 & !(given.0 & self.banned_keywords(permanent).0));
        }
        self.instruction(|cx| ops::become_copy(cx, source, permanent, values, duration), |_| true);
    }

    fn win_game(&mut self, player: PlayerId) {
        ops::win_game(self, player);
    }

    fn add_extra_turns(&mut self, player: PlayerId, count: u32) {
        for _ in 0..count {
            self.add_extra_turn(player);
        }
    }

    fn add_extra_turn(&mut self, player: PlayerId) -> Option<u32> {
        if self.g.state.player(player).lost {
            return None;
        }
        // A number no other extra turn has had (the timestamps only count up), never 0, which names an ordinary turn.
        let id = self.g.state.timestamp() + 1;
        let mut turns = self.g.state.extra_turns.clone();
        turns.push(cantrip_state::ExtraTurn { player, id });
        self.g.state.set_extra_turns(turns);
        Some(id)
    }

    fn gave_gift(&mut self, player: PlayerId, to: PlayerId, gift: Gift) {
        self.emit(Event::GaveGift { player, to, gift });
    }

    fn may_search(&self, searcher: PlayerId, library: PlayerId) -> bool {
        // CR 101.2, 701.23: a resolved rule forbids the player the search itself, whatever has them make it; a static one forbids a
        // spell or ability to cause it, and outside one there is no causer.
        !static_rules::search_barred(self, searcher)
            && self.effect_controller().is_none_or(|causer| cantrip_api::may_cause(self, causer, searcher, CauseKind::Search { library }))
    }

    fn searching(&mut self, searches: &[LibrarySearch], find: &mut dyn FnMut(&mut dyn cantrip_api::Game) -> Result<Vec<Vec<ObjectId>>, Suspend>) -> Result<Vec<Vec<ObjectId>>, Suspend> {
        searching::carry_out(self, searches, find)
    }

    fn scried(&mut self, player: PlayerId, count: u32, looked: u32) {
        self.emit(Event::Scried { player, count, looked });
    }

    fn surveilled(&mut self, player: PlayerId, count: u32, looked: u32) {
        self.emit(Event::Surveilled { player, count, looked });
    }

    fn manifested_dread(&mut self, player: PlayerId, graveyard: &[ObjectId]) {
        // At most two cards are looked at, so at most two go to the graveyard (CR 701.62a).
        let mut cards = [None; 2];
        for (slot, &card) in cards.iter_mut().zip(graveyard) {
            *slot = Some(card);
        }
        self.emit(Event::ManifestedDread { player, graveyard: cards });
    }

    fn connived(&mut self, permanent: ObjectId, player: PlayerId) {
        self.emit(Event::Connived { permanent, player });
    }

    fn explored(&mut self, permanent: ObjectId, player: PlayerId, revealed: ExploreReveal) {
        self.emit(Event::Explored { permanent, player, revealed });
    }

    fn discovered(&mut self, player: PlayerId, n: u32) {
        self.emit(Event::Discovered { player, n });
    }

    fn investigated(&mut self, player: PlayerId) {
        self.emit(Event::Investigated { player });
    }

    fn clashed(&mut self, player: PlayerId, won: bool) {
        self.emit(Event::Clashed { player, won });
    }

    fn voting_finished(&mut self, player: PlayerId, with: u32, against: u32) {
        self.emit(Event::VotingFinished { player, with, against });
    }

    fn additional_votes(&self, player: PlayerId) -> VotesBeyondFirst {
        let mut votes = VotesBeyondFirst::default();
        permissions::each_play_rule(self, self.cards(), player, |_, rule| match rule {
            PlayRule::MultipleVotes(n) => votes.compulsory += u32::from(*n),
            PlayRule::AdditionalVotes(n) => votes.optional += u32::from(*n),
            _ => {}
        });
        votes
    }

    fn additional_villainous_choices(&self, player: PlayerId) -> u32 {
        let mut additional = 0;
        for opponent in self.s().apnap().filter(|&p| p != player) {
            permissions::each_play_rule(self, self.cards(), opponent, |_, rule| {
                if let PlayRule::OpponentsAdditionalVillainousChoices(n) = rule {
                    additional += u32::from(*n);
                }
            });
        }
        additional
    }

    fn cumulative_upkeep(&mut self, permanent: ObjectId, player: PlayerId, paid: bool) {
        self.emit(Event::CumulativeUpkeep { permanent, player, paid });
    }

    fn echo_paid(&mut self, permanent: ObjectId, player: PlayerId) {
        self.emit(Event::EchoPaid { permanent, player });
    }

    fn bent(&mut self, player: PlayerId, bending: Bending) {
        self.emit(Event::Bent { player, bending });
    }

    fn attach(&mut self, attachment: ObjectId, host: ObjectId) -> bool {
        ops::attach_all(self, &[(attachment, host)])
    }

    fn attach_as_though_to_a_creature(&mut self, equipment: ObjectId, host: ObjectId) -> bool {
        ops::attach_as_though_to_a_creature(self, equipment, host)
    }

    fn attach_all(&mut self, attaching: &[(ObjectId, ObjectId)]) -> bool {
        ops::attach_all(self, attaching)
    }

    fn attach_to_player(&mut self, aura: ObjectId, player: PlayerId) -> bool {
        ops::attach_to_player(self, aura, player)
    }

    fn timestamp_order(&mut self, objects: &[ObjectId], gaining: NewTimestamp) -> Result<Vec<ObjectId>, Suspend> {
        timestamp_order::on_the_battlefield(self, objects, gaining).map_err(|_| Suspend)
    }

    fn order_exiled(&mut self, player: PlayerId, exiled: &[ObjectId]) -> Result<(), Suspend> {
        timestamp_order::of_exiled(self, player, exiled).map_err(|_| Suspend)
    }

    fn unattach(&mut self, attachment: ObjectId) {
        ops::unattach(self, attachment);
    }

    fn pair(&mut self, creature: ObjectId, other: ObjectId, player: PlayerId) -> bool {
        pairing::pair(self, creature, other, player)
    }

    fn tap(&mut self, permanent: ObjectId) {
        let by = self.doer();
        ops::tap(self, permanent, by);
    }

    fn tap_together(&mut self, permanents: &[ObjectId]) {
        let by = self.doer();
        ops::tap_together(self, permanents, by);
    }

    fn tap_together_by_controllers(&mut self, permanents: &[ObjectId]) {
        ops::tap_together_by_controllers(self, permanents);
    }

    fn tap_together_by(&mut self, by: PlayerId, permanents: &[ObjectId]) {
        ops::tap_together(self, permanents, by);
    }

    fn pay_with_permanents(&mut self, player: PlayerId, how: PermanentAction, chosen: &[ObjectId], by: Option<Linked>) -> bool {
        crate::pay::executor::pay_permanents(self, player, how, chosen, by).len() == chosen.len()
    }

    fn untap(&mut self, permanent: ObjectId) {
        ops::untap(self, permanent);
    }

    fn untap_together(&mut self, permanents: &[ObjectId]) {
        ops::untap_together(self, permanents);
    }

    fn exert(&mut self, permanent: ObjectId) {
        let player = self.doer();
        ops::exert(self, permanent, player);
    }

    fn exert_by(&mut self, by: PlayerId, permanent: ObjectId) {
        ops::exert(self, permanent, by);
    }

    fn tap_to_pay(&mut self, by: PlayerId, permanent: ObjectId) -> bool {
        if !ops::tap_quietly(self, permanent) {
            return false;
        }
        self.emit(Event::Tapped { permanent, player: by });
        true
    }

    fn monstrosity(&mut self, permanent: ObjectId, counters: i32) {
        let by = self.doer();
        ops::monstrosity(self, permanent, counters, by);
    }

    fn become_saddled(&mut self, permanent: ObjectId) {
        ops::saddle(self, permanent);
    }

    fn become_crewed(&mut self, permanent: ObjectId) {
        ops::crew(self, permanent);
    }

    fn solve(&mut self, permanent: ObjectId) {
        ops::solve(self, permanent);
    }

    fn renown(&mut self, permanent: ObjectId, counters: i32) {
        let by = self.doer();
        ops::renown(self, permanent, counters, by);
    }

    fn suspect(&mut self, permanent: ObjectId) {
        ops::suspect(self, permanent);
    }

    fn the_ring_tempts(&mut self, player: PlayerId, bearer: Option<ObjectId>) {
        designations::ring_tempts(self, player, bearer);
    }

    fn unsuspect(&mut self, permanent: ObjectId) {
        ops::unsuspect(self, permanent);
    }

    fn end_goads(&mut self, creatures: &[ObjectId]) {
        ops::end_goads(self, creatures);
    }

    fn fight_together(&mut self, pairs: &[(ObjectId, ObjectId)]) -> DamageResult {
        ops::fight(self, pairs)
    }

    fn create_tokens_attacking(&mut self, tokens: &[(CardId, PlayerId)], tapped: bool, defender: Target) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_tokens_attacking(self, tokens, tapped, defender).map_err(|_| Suspend)
    }

    fn create_tokens_attacking_each(&mut self, token: CardId, controller: PlayerId, tapped: bool, entries: &[EntersAttacking]) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_tokens_attacking_each(self, token, controller, tapped, entries).map_err(|_| Suspend)
    }

    fn create_tokens_worded(&mut self, tokens: &[(CardId, PlayerId)], tapped: bool, attacking: Option<Target>, words: Words) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_tokens_worded(self, tokens, tapped, None, &[], words, None, attacking).map_err(|_| Suspend)
    }

    fn create_tokens_attached(&mut self, tokens: &[(CardId, PlayerId, Target)]) -> Result<Vec<ObjectId>, Suspend> {
        ops::create_tokens_attached(self, tokens).map_err(|_| Suspend)
    }

    fn gain_life(&mut self, player: PlayerId, amount: i32) {
        // CR 107.1b: an amount that works out below zero is zero - no life gained, and none lost.
        if amount > 0 {
            ops::change_life(self, player, amount);
        }
    }


    fn can_lose_life(&self, player: PlayerId) -> bool {
        !static_rules::cant_lose_life(self, self.cards(), player) && !ops::life_total_cant_change(self.s(), player)
    }

    fn stations_using_toughness(&self, creature: ObjectId) -> bool {
        static_rules::stations_by_toughness(self, creature)
    }

    fn lethal_damage(&self, creature: ObjectId) -> i32 {
        static_rules::lethal_damage_to(self, creature, &self.chars(creature))
    }

    fn cascade_land_sources(&self, player: PlayerId) -> Vec<ObjectId> {
        static_rules::cascade_land_sources(self, player)
    }

    fn payable_resolution_life(&self, player: PlayerId) -> u32 {
        pay::bans::payable_life(self, player).max(0) as u32
    }

    fn pay_life_with_permanents(&mut self, source: ObjectId, permanents: &[ObjectId], payments: &[(PlayerId, u32, ObjectId)]) {
        ops::pay_life_with_permanents(self, source, permanents, payments)
    }

    fn pay_life_or_sacrifice(&mut self, source: ObjectId, permanents: &[(PlayerId, ObjectId)], payments: &[(PlayerId, u32, ObjectId)]) {
        ops::pay_life_or_sacrifice(self, source, permanents, payments)
    }

    fn lose_life(&mut self, player: PlayerId, amount: i32) {
        // CR 107.1b: an amount that works out below zero is zero - no life lost, and none gained.
        if amount > 0 {
            ops::change_life(self, player, -i64::from(amount));
        }
    }

    fn lose_life_together(&mut self, losses: &[(PlayerId, i32)]) -> i32 {
        ops::lose_life_together(self, losses)
    }

    fn one_event(&mut self, event: &mut dyn FnMut(&mut dyn cantrip_api::Game)) {
        Cx::one_event(self, |cx| event(cx));
    }

    fn together(&mut self, parts: &[Together]) -> i32 {
        let parts: Vec<_> = parts.iter().map(|&part| (None, part)).collect();
        ops::together(self, &parts)
    }

    fn set_life_total(&mut self, player: PlayerId, total: i32) {
        let life = self.g.state.player(player).life;
        ops::change_life(self, player, i64::from(total) - i64::from(life));
    }

    fn add_mana(&mut self, player: PlayerId, mana: Mana, amount: u32) {
        self.add_mana_with(player, mana, amount, None, ManaLasts::Step);
    }

    fn add_mana_when_spent_this_turn(&mut self, player: PlayerId, mana: Mana, amount: u32, source: ObjectId, ability: AbilityRef) {
        let rider = self.g.state.new_mana_rider();
        let outer = std::mem::replace(&mut self.g.mana_rider, rider);
        self.add_mana(player, mana, amount);
        self.g.mana_rider = outer;
        // No mana, none to wait for.
        if self.g.state.mana_from.iter().any(|e| e.rider == rider) {
            self.delayed(DelayedWhen::ThatManaThisTurn(rider), source, player, ability, Target::None, None);
        }
    }

    fn add_mana_with(&mut self, player: PlayerId, mana: Mana, amount: u32, restriction: Option<ManaRestriction>, lasts: ManaLasts) {
        // Every effect that adds restricted mana comes through here, whose restriction no build checks as
        // `Adds::only_for`'s: one the host has no word for would stop a table as soon as the pool is shown.
        if let Some(r) = restriction
            && (cfg!(debug_assertions) || layers::verifying())
        {
            assert!(r.is_known(), "a mana restriction with no name in ManaRestriction::NAMED, so no word on the wire: {}", r.name());
        }
        let made = Produced { to: player, mana, amount, restriction, lasts, kinds: self.mana_source_kinds() };
        // What a mana ability holds meets the replacement effects whole, once its effect is done (`pay::window`).
        if self.mana_source.is_some() && self.hold(made) {
            return;
        }
        let source = self.mana_source();
        for p in replace::added_mana(self, made, source, self.acting_player()) {
            self.hold(p);
            takeback::add_mana(self, p.to, p.mana, p.amount, source, p.restriction, p.lasts, p.kinds);
        }
    }

    fn add_mana_in_any_combination(&mut self, asker: &Asker, colors: ColorSet, count: u32) -> Result<(), Suspend> {
        pay::window::add_in_any_combination(self, asker, colors, count, None, ManaLasts::Step)
    }

    fn add_mana_in_any_combination_with(
        &mut self,
        asker: &Asker,
        colors: ColorSet,
        count: u32,
        restriction: Option<ManaRestriction>,
        lasts: ManaLasts,
    ) -> Result<(), Suspend> {
        pay::window::add_in_any_combination(self, asker, colors, count, restriction, lasts)
    }

    fn empty_mana_pool(&mut self, player: PlayerId) -> ManaPool {
        let mut lost = self.g.state.player(player).pool;
        for (_, restricted) in self.g.state.restricted_of(player) {
            for (total, amount) in lost.0.iter_mut().zip(restricted.0) { *total += amount; }
        }
        // `Turn` is the longest intrinsic mana lifetime. An explicit loss is unrelated to step/phase boundaries,
        // so no static `mana_kept` rule applies. This also removes source, snow and restriction provenance. A static ability
        // that turns the mana that would be lost into other mana does apply (CR 614.1a, Ozai, the Phoenix King): that mana stays,
        // and nothing is lost. With more than one, the player chooses which applies (CR 616.1), and the others then have nothing
        // to replace. This operation cannot stop at the question: until it is answered the run goes on with the first, and it is
        // replayed with the answer (`Cx::ask_core`, as `replace::choose` is). Outside a frame no one can be asked.
        let all = static_rules::mana_lost_becomes(self);
        let mut becomes = static_rules::only_mana_lost_becomes(&all, player);
        if static_rules::mana_lost_becomes_choice(&all, player) && self.g.state.would_lose_mana(player, ManaLasts::Turn, [false; 6]) {
            let first = all.iter().find(|&&(p, _, _)| p == player).map(|&(_, mana, _)| mana);
            becomes = if self.frame < self.g.state.agenda.len() { static_rules::choose_mana_lost_becomes(self, player, &all).unwrap_or(first) } else { first };
        }
        self.g.state.empty_mana_keeping(player, ManaLasts::Turn, [false; 6], becomes);
        if becomes.is_some() {
            lost = ManaPool::default();
        }
        // "A player losing unspent mana causes that player to lose that much life" (CR 119.3), as part of losing it.
        if !lost.is_empty() && static_rules::lost_mana_costs_life(self) {
            ops::change_life(self, player, -i64::from(lost.total()));
        }
        lost
    }

    fn give_unspent_mana(&mut self, from: PlayerId, to: PlayerId) {
        let held: Vec<ManaFrom> = self.g.state.mana_from_of(from).copied().collect();
        // All of it is lost, or none: a rule that turns it into other mana turns all of it (`empty_mana_pool`).
        if self.empty_mana_pool(from).is_empty() {
            return;
        }
        for e in held {
            let lasts = if to == from { e.lasts } else { ManaLasts::Step };
            for mana in Mana::ALL.into_iter().filter(|&m| e.pool.get(m) > 0) {
                self.g.state.add_mana_riding(to, mana, e.pool.get(mana), e.source, e.restriction, lasts, e.kinds, e.rider);
            }
        }
    }

    fn activate_a_mana_ability_of(&mut self, player: PlayerId, source: ObjectId, of: &[ObjectId]) -> Result<Option<ObjectId>, Suspend> {
        pay::window::activate_mana_ability_of(self, player, source, of).map_err(|_| Suspend)
    }

    fn become_day(&mut self) -> Result<(), Suspend> {
        day_night::become_designation(self, DayNight::Day).map_err(|_| Suspend)
    }

    fn become_night(&mut self) -> Result<(), Suspend> {
        day_night::become_designation(self, DayNight::Night).map_err(|_| Suspend)
    }

    fn note_done(&mut self, item: &StackItem) {
        self.record_by(Event::Done { source: item.object, ability: item.ability, player: item.controller }, item.instance);
    }

    fn note_cast_done(&mut self, item: &StackItem, waiting: usize) {
        self.note_done(item);
        for at in (waiting..self.g.state.triggers.len()).rev() {
            let trigger = &self.g.state.triggers[at];
            if trigger.source == item.object && trigger.asked() == item.asked() && trigger.controller == item.controller {
                self.g.state.trigger_remove(at);
            }
        }
    }

    fn add_mana_until_end_of_combat(&mut self, player: PlayerId, mana: Mana, amount: u32) {
        self.add_mana_with(player, mana, amount, None, ManaLasts::Combat);
    }

    fn add_mana_until_end_of_turn(&mut self, player: PlayerId, mana: Mana, amount: u32) {
        self.add_mana_with(player, mana, amount, None, ManaLasts::Turn);
    }

    fn add_restricted_mana(&mut self, player: PlayerId, mana: Mana, amount: u32, restriction: ManaRestriction) {
        self.add_mana_with(player, mana, amount, Some(restriction), ManaLasts::Step);
    }

    fn add_counters(&mut self, object: ObjectId, kind: CounterKind, amount: i32) {
        // Taking counters off is `remove_counters`. A number of counters that works out below zero is zero (CR 107.1b):
        // `counters::put` puts none, and takes none off.
        let by = self.doer();
        counters::put(self, object, kind, amount, by, counters::How::Effect);
    }

    fn add_counters_with_limit(&mut self, object: ObjectId, kind: CounterKind, amount: i32, maximum_total: i32) {
        let by = self.doer();
        counters::put_with_limit(self, object, kind, amount, by, maximum_total);
    }

    fn add_counters_together(&mut self, puts: &[(ObjectId, CounterKind, i32)]) {
        let by = self.doer();
        self.put_counters_together(puts.iter().map(|&(object, kind, amount)| (by, object, kind, amount)), puts.len());
    }

    fn add_counters_by(&mut self, by: PlayerId, object: ObjectId, kind: CounterKind, amount: i32) {
        counters::put(self, object, kind, amount, by, counters::How::Effect);
    }

    fn pay_counter_cost(&mut self, payer: PlayerId, puts: &[(ObjectId, CounterKind, i32)]) -> bool {
        counters::pay_cost(self, payer, puts)
    }

    fn pay_bottom_cost(&mut self, payer: PlayerId, parts: &[Vec<ObjectId>]) -> bool {
        ops::pay_bottom_cost(self, payer, parts)
    }

    fn add_counters_together_by(&mut self, puts: &[(PlayerId, ObjectId, CounterKind, i32)]) {
        self.put_counters_together(puts.iter().copied(), puts.len());
    }

    fn move_counters(&mut self, from: ObjectId, to: ObjectId, kind: CounterKind, amount: i32) -> i32 {
        counters::mv(self, from, to, kind, amount)
    }

    fn move_all_counters(&mut self, from: ObjectId, to: ObjectId) -> i32 {
        counters::move_all(self, from, to)
    }

    fn move_counters_together(&mut self, moves: &[(ObjectId, ObjectId, CounterKind, i32)]) -> i32 {
        counters::move_among(self, moves)
    }

    fn remove_counters(&mut self, object: ObjectId, kind: CounterKind, amount: i32) -> i32 {
        let before = self.g.state.obj(object).counters(kind);
        counters::remove(self, object, kind, amount);
        before - self.g.state.obj(object).counters(kind)
    }

    fn remove_counters_up_to(&mut self, player: PlayerId, source: ObjectId, object: ObjectId, maximum: u32) -> Result<u32, Suspend> {
        counters::remove_up_to(self, player, source, object, maximum).map_err(|_| Suspend)
    }

    fn remove_a_counter_from_among(&mut self, player: PlayerId, source: ObjectId, permanents: &[ObjectId]) -> Result<bool, Suspend> {
        counters::remove_one_from_among(self, player, source, permanents).map_err(|_| Suspend)
    }

    fn choose_counter_kind(&mut self, player: PlayerId, source: ObjectId, object: ObjectId) -> Result<Option<CounterKind>, Suspend> {
        // A permanent that has left, or is phased out (CR 702.26b), has no counters to choose among.
        if !layers::live(self.s(), object) || self.s().obj(object).zone.is(ZoneKind::PhasedOut) {
            return Ok(None);
        }
        counters::choose_kind(self, player, source, object, false, |_, _| true).map_err(|_| Suspend)
    }

    fn choose_counter_kind_to_remove(&mut self, player: PlayerId, source: ObjectId, object: ObjectId, onto: Option<ObjectId>) -> Result<Option<CounterKind>, Suspend> {
        if !layers::live(self.s(), object) || self.s().obj(object).zone.is(ZoneKind::PhasedOut) {
            return Ok(None);
        }
        let possible = |cx: &Cx, kind| {
            counters::removable(cx, object, kind)
                && onto.is_none_or(|onto| !static_rules::counters_banned(cx, cx.cards(), onto, cx.s().obj(onto).controller, kind))
        };
        counters::choose_kind(self, player, source, object, false, possible).map_err(|_| Suspend)
    }

    fn choose_counter_kind_to_pay(&mut self, player: PlayerId, source: ObjectId, object: ObjectId) -> Result<Option<CounterKind>, Suspend> {
        match counters::choose_kind(self, player, source, object, true, |cx, kind| counters::removable(cx, object, kind)) {
            Ok(kind) => Ok(kind),
            Err(Stop::Cancel) => Ok(None),
            Err(Stop::Suspend) => Err(Suspend),
        }
    }

    fn remove_counters_to_pay(&mut self, payer: PlayerId, source: ObjectId, permanents: &[ObjectId], kind: Option<CounterKind>, total: u32) -> Result<Option<Vec<ObjectId>>, Suspend> {
        match counters::remove_to_pay(self, payer, source, permanents, kind, total) {
            Ok(from) => Ok(Some(from)),
            Err(Stop::Cancel) => Ok(None),
            Err(Stop::Suspend) => Err(Suspend),
        }
    }

    fn put_counters_to_pay(&mut self, payer: PlayerId, object: ObjectId, kind: CounterKind, amount: u32) {
        counters::put(self, object, kind, amount as i32, payer, counters::How::Cost);
    }

    fn pay_life(&mut self, payer: PlayerId, amount: u32) {
        ops::pay_life(self, payer, pay::bans::life_paid(amount));
    }

    fn pay_energy(&mut self, payer: PlayerId, amount: u32) {
        ops::pay_energy(self, payer, amount);
    }

    fn add_effect(&mut self, source: ObjectId, affected: ObjectId, kind: EffectKind, duration: Duration) {
        // One change, though control and the "for as long as" durations it ends are settled with it.
        self.instruction(|cx| cx.begin_effect(source, affected, kind, duration), |_| true);
    }

    fn add_player_effect(&mut self, controller: PlayerId, source: ObjectId, kind: EffectKind, duration: Duration) {
        debug_assert!(kind.outlives_affected(), "a player's effect is about the player, not an object");
        let timestamp = self.g.state.timestamp();
        let words = self.granting_words(source, kind);
        let effect = ContinuousEffect { source, controller, timestamp, affected: source, kind, duration, words };
        // "For as long as [the source] remains on the battlefield" is over before it begins once the source has left (CR 611.2b).
        if ops::source_departed(self.s(), &effect) {
            return;
        }
        self.g.state.effect_push(effect);
        self.state_changed();
    }

    fn control_until_resolved(&mut self, item: &StackItem, player: PlayerId) {
        // One who has left the game controls no one: what would give them control of a player never begins (CR 800.4a).
        if !self.g.state.in_game(item.controller) {
            return;
        }
        let controllers = resolve::player_controllers(self.s());
        let timestamp = self.g.state.timestamp();
        let kind = EffectKind::ControlsPlayer(player);
        let duration = Duration::UntilResolved(item.serial);
        self.g.state.effect_push(ContinuousEffect { source: item.object, controller: item.controller, timestamp, affected: item.object, kind, duration, words: Words::NONE });
        self.g.takeback.controls_until_resolved = true;
        self.state_changed();
        ops::record_player_control(self, &controllers);
    }

    fn control_while_spell_resolves(&mut self, item: &StackItem, player: PlayerId, spell: ObjectId) {
        if !self.g.state.stack.iter().any(|i| i.kind == StackKind::Spell && i.object == spell) || !self.g.state.in_game(item.controller) {
            return;
        }
        let timestamp = self.g.state.timestamp();
        let kind = EffectKind::ControlNext { player, window: ControlWindow::Resolution };
        self.g.state.effect_push(ContinuousEffect { source: item.object, controller: item.controller, timestamp, affected: spell, kind, duration: Duration::Indefinite, words: Words::NONE });
        self.state_changed();
    }

    fn settle_once(&mut self, instruction: &mut dyn FnMut(&mut dyn cantrip_api::Game)) {
        ops::as_one_instruction(self, |cx| instruction(cx));
    }

    fn counter(&mut self, spell: ObjectId) {
        resolve::counter(self, spell);
    }

    fn counter_to(&mut self, spell: ObjectId, to: CounterTo) {
        resolve::counter_to(self, spell, to);
    }

    fn counter_onto_battlefield(&mut self, spell: ObjectId, player: PlayerId) -> Result<(), Suspend> {
        resolve::counter_onto_battlefield(self, spell, player).map_err(|_| Suspend)
    }

    fn change_controller(&mut self, spell: ObjectId, player: PlayerId) {
        // One change, though the "for as long as" durations it ends are settled with it.
        self.instruction(|cx| ops::change_spell_controller(cx, spell, player), |_| true);
    }

    fn exile_spell_instead(&mut self, spell: ObjectId, instead: ExileInstead) {
        self.instruction(|cx| ops::set_spell_exile_instead(cx, spell, instead), |_| true);
    }

    fn change_target(&mut self, of: Target, chooser: PlayerId) -> Result<(), Suspend> {
        ops::change_target(self, of, chooser, ops::NewTarget::Any).map_err(|_| Suspend)
    }

    fn change_target_where(&mut self, of: Target, chooser: PlayerId, new: fn(&dyn Query, Target) -> bool) -> Result<(), Suspend> {
        ops::change_target(self, of, chooser, ops::NewTarget::Where(new)).map_err(|_| Suspend)
    }

    fn change_target_to(&mut self, of: Target, to: ObjectId, chooser: PlayerId) -> Result<(), Suspend> {
        ops::change_target(self, of, chooser, ops::NewTarget::This(to)).map_err(|_| Suspend)
    }

    fn change_a_target_to(&mut self, of: Target, to: ObjectId, chooser: PlayerId) -> Result<(), Suspend> {
        ops::change_a_target_to(self, of, to, chooser).map_err(|_| Suspend)
    }

    fn reselect_targets_at_random(&mut self, of: Target, allowed: &dyn Fn(&dyn Query, Target) -> bool) {
        ops::reselect_targets_at_random(self, of, allowed);
    }

    fn choose_new_targets(&mut self, of: Target, chooser: PlayerId) -> Result<(), Suspend> {
        ops::choose_new_targets(self, of, chooser).map_err(|_| Suspend)
    }

    fn remove_spell(&mut self, spell: ObjectId, to: CounterTo) {
        resolve::remove_spell(self, spell, to);
    }

    fn counter_item(&mut self, object: ObjectId, hint: usize) {
        resolve::counter_item(self, object, hint);
    }

    fn counter_items(&mut self, items: &[(ObjectId, usize)]) -> u32 {
        resolve::counter_items(self, items)
    }

    fn can_be_countered(&self, countered: Target) -> bool {
        resolve::would_counter(self, countered)
    }

    fn reveal(&mut self, player: PlayerId, cards: &[ObjectId]) {
        for &card in cards {
            self.emit(Event::Revealed { player, card });
        }
    }

    fn begin_effect_reveal(&mut self, player: PlayerId, cards: &[ObjectId]) {
        let frame = self.frame;
        let start = count_u32(self.g.log.len());
        if frame < self.s().agenda.len() { self.st().update_frame(frame, |f| { f.effect_reveal_start.get_or_insert(start); }); }
        for &card in cards { self.record(Event::EffectRevealScope { card, open: true }); }
        self.reveal(player, cards);
    }

    fn end_effect_reveal(&mut self, cards: &[ObjectId]) {
        for &card in cards { self.record(Event::EffectRevealScope { card, open: false }); }
    }

    fn target_legal(&self, item: &StackItem, slot: usize) -> bool {
        resolve::target_legal(self.g.cards, &self.g.state, &self.g.log, item, slot)
    }

    fn may_pay(&mut self, asker: Asker, subject: ObjectId, cost: Cost, question: &'static Question) -> Result<bool, Suspend> {
        pay::resolution::may_pay(self, asker, subject, &cost, question).map_err(|_| Suspend)
    }

    fn echo_for_nothing(&self, player: PlayerId) -> bool {
        let mut free = false;
        permissions::each_play_rule(self, self.g.cards, player, |_, rule| free |= matches!(rule, PlayRule::EchoForNothing));
        free
    }

    fn may_pay_worded(&mut self, asker: Asker, subject: ObjectId, cost: Cost, wording: cantrip_api::Wording) -> Result<bool, Suspend> {
        pay::resolution::may_pay(self, asker, subject, &cost, wording).map_err(|_| Suspend)
    }

    fn may_pay_x_worded(&mut self, asker: Asker, subject: ObjectId, cost: Cost, x: PayX, wording: cantrip_api::Wording) -> Result<Option<u32>, Suspend> {
        pay::resolution::may_pay_x(self, asker, subject, &cost, x, wording).map_err(|_| Suspend)
    }

    fn may_pay_exiling(&mut self, asker: Asker, with: &[ObjectId], cost: Cost, question: &'static Question) -> Result<bool, Suspend> {
        pay::resolution::may_pay_exiling(self, asker, with, &cost, question).map_err(|_| Suspend)
    }

    fn may_pay_cumulative_upkeep(&mut self, asker: Asker, subject: ObjectId, cost: Cost, question: &'static Question) -> Result<bool, Suspend> {
        pay::resolution::may_pay_cumulative_upkeep(self, asker, subject, &cost, question).map_err(|_| Suspend)
    }

    fn may_pay_x(&mut self, asker: Asker, subject: ObjectId, cost: Cost, x: PayX, question: &'static Question) -> Result<Option<u32>, Suspend> {
        pay::resolution::may_pay_x(self, asker, subject, &cost, x, question).map_err(|_| Suspend)
    }

    fn may_pay_counted(&mut self, asker: Asker, subject: ObjectId, cost: Cost, question: &'static Question) -> Result<Option<u32>, Suspend> {
        pay::resolution::may_pay_counted(self, asker, subject, &cost, question).map_err(|_| Suspend)
    }

    fn may_pay_times(&mut self, asker: Asker, subject: ObjectId, mana: ManaCost, most: u32, question: &'static Question) -> Result<u32, Suspend> {
        pay::resolution::may_pay_times(self, asker, subject, mana, most, question).map_err(|_| Suspend)
    }

    fn could_cast_during_resolution(&mut self, card: ObjectId) -> bool {
        let Some(player) = self.resolving().map(|i| i.controller) else { return false };
        cast::ways::could_cast_during_resolution(self, card, player, false)
    }

    fn could_cast_during_resolution_by(&mut self, card: ObjectId, player: PlayerId) -> bool {
        cast::ways::could_cast_during_resolution(self, card, player, false)
    }

    fn could_play_land_during_resolution(&self, card: ObjectId) -> bool {
        lands::could_play_land_during_resolution(self, card)
    }

    fn play_land_during_resolution(&mut self, card: ObjectId) -> Result<Option<ObjectId>, Suspend> {
        lands::play_land_during_resolution(self, card).map_err(|_| Suspend)
    }

    fn land_ways_during_resolution_by(&self, card: ObjectId, player: PlayerId) -> Vec<u8> {
        lands::land_ways_during_resolution(self, card, player)
    }

    fn play_land_during_resolution_by(&mut self, card: ObjectId, player: PlayerId, way: u8) -> Result<Option<ObjectId>, Suspend> {
        lands::play_land_during_resolution_by(self, card, player, way).map_err(|_| Suspend)
    }

    fn cast_during_resolution(&mut self, card: ObjectId, instead: Option<ManaCost>) -> Result<bool, Suspend> {
        cast::cast_during_resolution(self, card, CastTerms { instead, ..Default::default() }).map_err(|_| Suspend)
    }

    fn cast_ways_during_resolution(&mut self, card: ObjectId) -> Vec<CastWay> {
        let Some(player) = self.resolving().map(|i| i.controller) else { return Vec::new() };
        cast::ways::cast_ways_during_resolution(self, card, player, false)
    }

    fn cast_ways_during_resolution_by(&mut self, card: ObjectId, player: PlayerId) -> Vec<CastWay> {
        cast::ways::cast_ways_during_resolution(self, card, player, false)
    }

    fn cast_ways_during_resolution_as(&mut self, card: ObjectId, terms: CastTerms) -> Vec<CastWay> {
        cast::ways::cast_ways_as(self, card, terms)
    }

    fn chars_as_cast(&mut self, card: ObjectId, way: u8, player: PlayerId) -> Chars {
        cast::as_cast::spell_chars_as_cast(self, card, way, player)
    }

    fn cast_during_resolution_as(&mut self, card: ObjectId, terms: CastTerms) -> Result<bool, Suspend> {
        cast::cast_during_resolution(self, card, terms).map_err(|_| Suspend)
    }

    fn cast_trial(&self, card: ObjectId, terms: CastTerms) -> Box<dyn cantrip_api::CastTrial> {
        Box::new(speculate::cast_trial(self, card, terms))
    }

    fn create_copy(&mut self, of: ObjectId, player: PlayerId) -> Option<ObjectId> {
        ops::copy_card(self, of, player)
    }

    fn create_copy_in_exile(&mut self, of: ObjectId, player: PlayerId) -> Option<ObjectId> {
        ops::copy_card_into(self, of, player, Zone::exile(player))
    }

    fn create_copy_of_card(&mut self, card: CardId, player: PlayerId, kind: ZoneKind) -> Option<ObjectId> {
        ops::copy_values_into(self, Copiable::of(card), player, Zone::new(kind, player))
    }

    fn allow_play(&mut self, card: ObjectId, player: PlayerId, grant: PlayGrant) {
        let foretold = self.g.state.obj(card);
        if grant.foretell != Foretell::No && foretold.face_down && foretold.zone.is(ZoneKind::Exile) {
            // "That card's owner may look at that card as long as it remains in exile" (CR 702.143a, 702.143d).
            self.g.state.update_obj(card, |o| o.seen_by |= 1 << o.owner.0);
        }
        self.permit(Playable::Card(card), card, player, grant);
    }

    fn become_plotted(&mut self, card: ObjectId) {
        if !self.g.state.obj(card).zone.is(ZoneKind::Exile) {
            return;
        }
        let owner = self.g.state.obj(card).owner;
        self.permit(Playable::Card(card), card, owner, PlayGrant::PLOT);
        self.emit(Event::Plotted { card, player: owner });
    }

    fn allow_play_exiled_with(&mut self, by: Linked, player: PlayerId, grant: PlayGrant, one: bool) {
        self.permit(Playable::ExiledWith { by, one, owned: false }, by.object, player, grant);
    }

    fn allow_play_own_exiled_with(&mut self, by: Linked, player: PlayerId, grant: PlayGrant) {
        self.permit(Playable::ExiledWith { by, one: false, owned: true }, by.object, player, grant);
    }

    fn could_cast_transformed_during_resolution(&mut self, card: ObjectId) -> bool {
        cast::ways::could_cast_transformed_during_resolution(self, card)
    }

    fn cast_transformed_during_resolution(&mut self, card: ObjectId) -> Result<bool, Suspend> {
        cast::cast_transformed_during_resolution(self, card).map_err(|_| Suspend)
    }

    fn could_cast_face_down_during_resolution(&mut self, card: ObjectId) -> bool {
        cast::ways::could_cast_face_down_during_resolution(self, card)
    }

    fn cast_face_down_during_resolution(&mut self, card: ObjectId) -> Result<Option<ObjectId>, Suspend> {
        cast::cast_face_down_during_resolution(self, card).map_err(|_| Suspend)
    }

    fn become_monarch(&mut self, player: PlayerId) {
        designations::become_monarch(self, player);
    }

    fn ascend(&mut self, player: PlayerId) {
        designations::ascend(self, player);
    }

    fn take_initiative(&mut self, player: PlayerId) {
        designations::take_initiative(self, player);
    }

    fn venture(&mut self, player: PlayerId) -> Result<(), Suspend> {
        designations::venture(self, player).map_err(|_| Suspend)
    }

    fn venture_into_the_dungeon(&mut self, player: PlayerId) -> Result<(), Suspend> {
        designations::venture_into_the_dungeon(self, player).map_err(|_| Suspend)
    }

    fn open_attraction(&mut self, player: PlayerId) -> Result<Option<ObjectId>, Suspend> {
        attractions::open(self, player).map_err(|_| Suspend)
    }

    fn roll_to_visit_attractions(&mut self, player: PlayerId) {
        attractions::roll_to_visit(self, player);
    }

    fn phase_out_until_visit_roll(&mut self, permanent: ObjectId, item: &StackItem) {
        attractions::phase_out_until_visit_roll(self, permanent, item);
    }

    fn prize_claimed(&mut self, player: PlayerId, attraction: ObjectId) {
        self.emit(Event::PrizeClaimed { player, permanent: attraction });
    }

    fn increase_speed(&mut self, player: PlayerId, amount: u8) {
        speed::increase(self, player, amount);
    }

    fn reduce_speed(&mut self, player: PlayerId, amount: u8, minimum: u8) {
        speed::reduce(self, player, amount, minimum);
    }

    fn damage_cant_be_prevented(&mut self) {
        let number = self.g.state.turn.number;
        self.g.state.update_turn(|t| t.no_prevention_turn = number);
    }

    fn allow_extra_loyalty_activations(&mut self, permanent: ObjectId, times: u8) {
        let player = self.g.state.obj(permanent).controller;
        let ability = AbilityRef { card: self.g.state.obj(permanent).card, index: activate::EXTRA_LOYALTY_ALLOWED };
        for _ in 0..times {
            self.record(Event::AbilityActivated { source: permanent, ability, player, by: Grant::NONE, types: TypeSet::NONE, serial: 0 });
        }
    }

    fn change_energy(&mut self, player: PlayerId, delta: i32) {
        let by = self.doer();
        ops::change_energy(self, player, delta, by);
    }

    fn proliferate(&mut self, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
        ops::proliferate(self, player, source).map_err(|_| Suspend)
    }

    fn set_copy(&mut self, object: ObjectId, copy: Copiable) {
        self.g.state.set_copiable(object, copy);
        if self.cards().statics[copy.card.0 as usize] {
            self.g.state.see_statics();
        }
        self.state_changed();
    }

    fn end_sentence(&mut self) {
        // The next sentence's continuous effect is another (CR 613.6), even within an instruction the engine holds open.
        if self.g.effect_scope.is_some() {
            self.settle_begun();
            self.g.effect_scope = Some(None);
        }
        self.judge_if_due();
    }

    fn one_instruction(&mut self, f: &mut dyn FnMut(&mut dyn cantrip_api::Game) -> Result<(), Suspend>) -> Result<(), Suspend> {
        self.instruction(|cx| f(cx), Result::is_ok)
    }
}

/// The ContinuousEffect type card code builds through `add_effect`.
pub use cantrip_state::ContinuousEffect;

#[allow(dead_code)]
fn _assert_rng_is_state(_: Rng) {}

/// Whether `player` may not see what `id` is: a card in a library or an Attraction deck, in another player's hand or sideboard, or face down
/// where they have not seen it (CR 401.2, 402.3, 406.3, 708.5).
fn hidden_from(state: &GameState, player: PlayerId, id: ObjectId) -> bool {
    let obj = state.obj(id);
    match obj.zone.kind() {
        ZoneKind::Library | ZoneKind::AttractionDeck => true,
        ZoneKind::Hand | ZoneKind::Sideboard => obj.zone.player != player,
        // A face-down permanent or spell: its controller may look at it (CR 708.5).
        ZoneKind::Battlefield | ZoneKind::PhasedOut | ZoneKind::Stack => obj.face_down && obj.controller != player,
        _ => obj.face_down && obj.seen_by & (1 << player.0) == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A zero-cost 1/1, to cast and attack with.
    static BODY: CardDef = CardDef {
        name: "Fork Body",
        types: TypeSet::of(&[CardType::Creature]),
        power: Some(1),
        toughness: Some(1),
        ..CardDef::BLANK
    };

    static OTHER: CardDef = CardDef { name: "Fork Other", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

    /// A real deal (shuffled, mulligans asked) of twenty bodies each, checked as it plays.
    fn deal() -> Game {
        let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&BODY])));
        let deck = vec![cards.id_of(&BODY); 20];
        let mut game = Game::new(cards, &Setup { decks: vec![deck.clone(), deck], seed: 7, shuffle: true, ..Setup::default() });
        game.verify = true;
        game.run();
        game
    }

    /// The same answer to the same question every time: keep, cast what is free, attack with everything, never block.
    fn answer_for(request: &Request) -> Answer {
        match &request.kind {
            RequestKind::Mulligan { .. } => Answer::No,
            RequestKind::ChooseStartingPlayer { candidates } => Answer::Player(candidates[0]),
            RequestKind::Priority { options } => match options.iter().find(|o| o.kind == ActionKind::CastSpell && o.targets_required == 0) {
                Some(cast) => Answer::Act(Action::of(cast)),
                None => Answer::Pass,
            },
            RequestKind::DeclareAttackers { eligible, players, .. } => Answer::Attack(eligible.iter().map(|&a| (a, Target::Player(players[0]))).collect()),
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand[..*count as usize].to_vec()),
            RequestKind::OrderTriggers { sources, .. } => Answer::Order((0..sources.len() as u32).collect()),
            other => panic!("no answer for {other:?}"),
        }
    }

    /// Plays up to `n` answers, and gives them back.
    fn play(game: &mut Game, n: usize) -> Vec<(u32, PlayerId, Answer)> {
        let mut given = Vec::new();
        for _ in 0..n {
            let Some(request) = game.pending().cloned() else { break };
            let answer = answer_for(&request);
            game.answer(request.id, request.player, answer.clone()).expect("legal");
            given.push((request.id, request.player, answer));
        }
        given
    }

    fn replay(game: &mut Game, answers: &[(u32, PlayerId, Answer)]) {
        for (request, player, answer) in answers {
            game.answer(*request, *player, answer.clone()).expect("legal");
        }
    }

    /// A fork plays on, goes back to its root and plays the same answers again to the same position, as a second fork and
    /// the real game do; the real game is untouched by any of it, and the fork holds only the journal's tail.
    #[test]
    fn a_game_forked_for_search_plays_on_and_comes_back_as_the_game_would() {
        let mut game = deal();
        while game.state.turn.number < 3 {
            assert!(!play(&mut game, 1).is_empty());
        }
        let (state, log, entries, nodes, at) = (game.state.clone(), game.log.clone(), game.state.journal.entries.len(), game.tree.len(), game.at);

        let mut fork = game.fork_for_search();
        let root = fork.checkpoint();
        assert!(root.0 as usize >= nodes, "the fork's ids begin past the game's");
        assert!(fork.state.journal.entries.len() < entries / 2, "the fork holds the journal's tail, not the game's");
        assert!(fork.state == state && fork.log == log);
        let answers = play(&mut fork, 40);
        assert!(answers.len() == 40 && fork.state.turn.number > state.turn.number);
        let (after, after_log) = (fork.state.clone(), fork.log.clone());

        fork.goto(root);
        assert!(fork.state == state && fork.log == log, "back at the root of the fork");
        // Another branch, then the same answers again: the tree's nodes are found and gone back down.
        play(&mut fork, 3);
        fork.goto(root);
        replay(&mut fork, &answers);
        assert!(fork.state == after && fork.log == after_log);

        let mut again = game.fork_for_search();
        replay(&mut again, &answers);
        assert!(again.state == after && again.log == after_log, "a second fork plays the answers out to the same position");

        assert!(game.state == state && game.log == log && game.tree.len() == nodes && game.at == at, "the real game is untouched");
        assert_eq!(game.state.journal.entries.len(), entries);
        replay(&mut game, &answers);
        assert!(game.state == after && game.log == after_log, "the real game plays the same answers to the same position");
    }

    /// A fork lets go of the branches a search will not go back to (`Game::prune`): the branch kept is gone back to as
    /// before, and the answers of a branch let go, given again, are played out again to the position they led to.
    #[test]
    fn a_fork_pruned_keeps_the_lines_asked_for_and_plays_the_others_again() {
        let mut game = deal();
        while game.state.turn.number < 3 {
            assert!(!play(&mut game, 1).is_empty());
        }
        let mut fork = game.fork_for_search();
        let root = fork.checkpoint();
        let (state, log) = (fork.state.clone(), fork.log.clone());
        let kept_answers = play(&mut fork, 12);
        let kept = fork.checkpoint();
        let (kept_state, kept_log) = (fork.state.clone(), fork.log.clone());
        // Another line: the same first answers, then a pass where the line kept cast, or no attack where it attacked.
        let (at, other) = kept_answers
            .iter()
            .enumerate()
            .find_map(|(i, (_, _, a))| match a {
                Answer::Act(_) => Some((i, Answer::Pass)),
                Answer::Attack(with) if !with.is_empty() => Some((i, Answer::Attack(Vec::new()))),
                _ => None,
            })
            .expect("the line kept has a choice to make otherwise");
        fork.goto(root);
        replay(&mut fork, &kept_answers[..at]);
        let branch = fork.checkpoint();
        let request = fork.pending().cloned().expect("a request");
        let mut gone_answers = vec![(request.id, request.player, other.clone())];
        fork.answer(request.id, request.player, other).expect("legal");
        gone_answers.extend(play(&mut fork, 8));
        let gone = fork.checkpoint();
        let (gone_state, gone_log) = (fork.state.clone(), fork.log.clone());
        let nodes = fork.tree.len();

        // From the line let go, the working state there: nothing is let go of the path it is on.
        assert_eq!(fork.prune(&[kept]), 0, "the game is on the other line: it is kept with the line asked for");
        fork.goto(branch);
        let let_go = fork.prune(&[kept]);
        assert!(let_go >= gone_answers.len(), "the other line is let go");
        assert_eq!(fork.tree.len(), nodes, "ids are not reused");
        fork.goto(kept);
        assert!(fork.state == kept_state && fork.log == kept_log, "the line kept is gone back to");
        fork.goto(root);
        assert!(fork.state == state && fork.log == log);
        // Played again, its requests are asked again, under new ids.
        fork.goto(branch);
        for (_, player, answer) in &gone_answers {
            let request = fork.pending().cloned().expect("a request");
            fork.answer(request.id, *player, answer.clone()).expect("legal");
        }
        assert!(fork.state == gone_state && fork.log == gone_log, "the line let go is played again to the same position");
        assert_ne!(fork.checkpoint(), gone, "as new nodes");
        assert_eq!(fork.tree.len(), nodes + gone_answers.len());
        fork.goto(kept);
        assert!(fork.state == kept_state && fork.log == kept_log);
    }

    /// A fork cannot go back into the true past: the game's own nodes are before its root.
    #[test]
    #[should_panic(expected = "before the root of a game forked for search")]
    fn a_fork_cannot_go_to_a_node_before_its_root() {
        let mut game = deal();
        play(&mut game, 10);
        let past = game.checkpoint();
        play(&mut game, 1);
        let mut fork = game.fork_for_search();
        fork.goto(past);
    }

    /// A reseeded fork draws from its own generator, and rolling back past a draw in the journal's tail does not bring the
    /// game's back.
    #[test]
    fn a_reseeded_fork_keeps_its_own_generator_through_its_journal() {
        let mut game = deal();
        play(&mut game, 10);
        let mut fork = game.fork_for_search();
        // A draw from the game's generator in the tail, before the reseed.
        fork.state.random(1000);
        fork.reseed(99);
        let seeded = fork.state.rng;
        assert_ne!(seeded, game.state.rng);
        let floor = Mark(fork.state.journal.base);
        fork.state.random(1000);
        fork.state.rollback(floor);
        assert_eq!(fork.state.rng, seeded, "every generator entry of the fork's journal is its own");
    }

    /// A shuffled library is dealt in the order shuffling the decklist's cards in place would have given, the generator drawing
    /// as it did, and its objects are numbered in that order: an id says where a card was dealt, not where it was listed.
    #[test]
    fn a_shuffled_library_is_dealt_in_shuffled_order_with_ids_in_that_order() {
        let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&BODY, &OTHER])));
        let decks: Vec<Vec<CardId>> = (0..2).map(|seat| (0..30).map(|i| cards.id_of(if (i * 7 + seat) % 3 == 0 { &OTHER } else { &BODY })).collect()).collect();
        let game = Game::new(cards, &Setup { decks: decks.clone(), seed: 7, shuffle: true, ..Setup::default() });
        // As it was dealt before: objects numbered in decklist order, each library shuffled in place, then the chooser drawn.
        let mut before = GameState::new(2, 7);
        for (seat, deck) in decks.iter().enumerate() {
            for &card in deck {
                let id = before.push_obj(Obj::new(card, PlayerId(seat as u8), Zone::library(PlayerId(seat as u8))));
                before.zone_push(Zone::library(PlayerId(seat as u8)), id);
            }
        }
        for p in before.seats() {
            turn::shuffle(&mut before, Zone::library(p));
        }
        let chooser = PlayerId(before.random(2) as u8);
        for p in game.state.seats() {
            let library = game.state.zone(Zone::library(p));
            let order = |s: &GameState, z: &[ObjectId]| z.iter().map(|&id| s.obj(id).card).collect::<Vec<_>>();
            assert_eq!(order(&game.state, library), order(&before, before.zone(Zone::library(p))));
            assert!(library.windows(2).all(|w| w[0] < w[1]), "ids in library order");
        }
        assert_eq!(game.state.turn.starting, chooser);
        assert_eq!(game.state.rng, before.rng);
    }
}

#[cfg(test)]
mod snow_cost_tests;

#[cfg(test)]
mod colored_reduction_tests;

#[cfg(test)]
mod shared_exile_helpers_tests;

#[cfg(test)]
mod non_target_attachment_tests;

#[cfg(test)]
mod attach_as_though_tests;

#[cfg(test)]
mod target_demands_tests;

#[cfg(test)]
mod copy_retarget_tests;

#[cfg(test)]
#[path = "empty_mana_tests.rs"]
mod empty_mana_tests;

#[cfg(test)]
mod lasting_restricted_mana_tests;

#[cfg(test)]
mod untap_limit_tests;

#[cfg(test)]
mod nonmana_mana_tap_tests;

#[cfg(test)]
mod attack_haste_tests;

#[cfg(test)]
mod attack_despite_defender_tests;

#[cfg(test)]
mod skip_step_tests;

#[cfg(test)]
mod entry_sacrifice_history_tests;

#[cfg(test)]
mod combat_payment_tests;

mod banding;

#[cfg(test)]
mod banding_tests;

#[cfg(test)]
#[path = "keyword_family_tests.rs"]
mod keyword_family_tests;

#[cfg(test)]
mod combat_group_tests;
#[cfg(test)]
mod another_players_hand_tests;

#[cfg(test)]
mod combat_delayed_tests;
