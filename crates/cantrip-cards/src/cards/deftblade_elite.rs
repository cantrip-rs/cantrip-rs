use cantrip_api::*;
use cantrip_mechanics::{prevention, provoke};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        provoke::TRIGGER,
        ability(
            cost("{1}{W}"),
            prevention::all_combat_damage_listed_first_this_turn,
            "{1}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.",
        ),
    ],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_TO_AND_BY
        .text("Prevent all combat damage that would be dealt to and dealt by this creature this turn.")],
    ..oracle::DEFTBLADE_ELITE
};
