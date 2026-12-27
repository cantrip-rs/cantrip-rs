use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::annihilator::<3>(
        "Annihilator 3 (Whenever this creature attacks, defending player sacrifices three permanents of their choice.)",
    )],
    keywords: Keywords::of(&[Keyword::CantBeBlockedExceptByThreeOrMore]),
    ..oracle::PATHRAZER_OF_ULAMOG
};
