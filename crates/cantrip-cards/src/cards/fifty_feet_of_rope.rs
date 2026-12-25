use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::first_target_cant_block_this_turn, "Climb Over \u{2014} {T}: Target Wall can't block this turn.").targets(&[targets::WALL]),
        ability(cost("{3}").and(TAP), effects::target_doesnt_untap_during_its_controllers_next_untap_step, "Tie Up \u{2014} {3}, {T}: Target creature doesn't untap during its controller's next untap step.")
            .targets(&[targets::CREATURE]),
        ability(cost("{4}").and(TAP), effects::venture_into_the_dungeon, "Rappel Down \u{2014} {4}, {T}: Venture into the dungeon. Activate only as a sorcery.").sorcery_speed(),
    ],
    ..oracle::FIFTY_FEET_OF_ROPE
};
