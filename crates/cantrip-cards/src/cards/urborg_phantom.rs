use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[ability(
        cost("{U}"),
        prevention::all_combat_damage_listed_first_this_turn,
        "{U}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_TO_AND_BY
        .text("Prevent all combat damage that would be dealt to and dealt by this creature this turn.")],
    ..oracle::URBORG_PHANTOM
};
