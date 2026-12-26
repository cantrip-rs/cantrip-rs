use cantrip_api::*;
use cantrip_mechanics::flashback;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[
        prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn."),
    ],
    ways: &[
        flashback::way(cost("{2}{G}"), "Flashback {2}{G}"),
    ],
    ..oracle::MOMENTS_PEACE
};
