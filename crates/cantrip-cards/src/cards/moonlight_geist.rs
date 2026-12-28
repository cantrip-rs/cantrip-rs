use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{W}"),
        prevention::all_combat_damage_listed_first_this_turn,
        "{3}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_TO_AND_BY
        .text("Prevent all combat damage that would be dealt to and dealt by this creature this turn.")],
    ..oracle::MOONLIGHT_GEIST
};
