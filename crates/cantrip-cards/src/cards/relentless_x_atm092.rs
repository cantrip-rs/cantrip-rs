use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeBlockedExceptByThreeOrMore]),
    abilities: &[ability(
        cost("{8}"),
        effects::return_this_card_with_counters::<{ CounterKind::Finality as usize }, 1, true>,
        "{8}: Return this card from your graveyard to the battlefield tapped with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::RELENTLESS_X_ATM092
};
