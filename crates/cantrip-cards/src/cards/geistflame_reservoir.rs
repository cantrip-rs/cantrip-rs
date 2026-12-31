use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

// "Whenever you cast an instant or sorcery spell, put a charge counter on this artifact." (CR 603.2): the spell is on the stack
// and the artifact is already on the battlefield, so the counter is put as the trigger resolves (CR 122.1).
// "{1}{R}, {T}, Remove any number of charge counters from this artifact: It deals that much damage to any target." (CR 107.3a, 120.3):
// the X announced as the cost is paid is the number of counters removed, read by damage_first_target_x.
// "{1}{R}, {T}: Exile the top card of your library. You may play that card this turn." (CR 602.2, 305.1, 514.2): the exiled card
// stays playable until the cleanup step of this turn.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::charge_counters_on_self::<1>,
            "Whenever you cast an instant or sorcery spell, put a charge counter on this artifact.",
        ),
        ability(
            cost("{1}{R}, {T}").and(remove_any_number_of_counters(CounterKind::Charge)),
            effects::damage_first_target_x,
            "{1}{R}, {T}, Remove any number of charge counters from this artifact: It deals that much damage to any target.",
        )
        .targets(&[targets::ANY]),
        ability(
            cost("{1}{R}, {T}"),
            library::exile_top_card_play_this_turn,
            "{1}{R}, {T}: Exile the top card of your library. You may play that card this turn.",
        ),
    ],
    ..oracle::GEISTFLAME_RESERVOIR
};
