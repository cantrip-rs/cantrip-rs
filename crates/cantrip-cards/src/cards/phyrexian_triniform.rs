use cantrip_api::*;
use cantrip_mechanics::{encore, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            tokens::create_phyrexian_golems::<3>,
            "When this creature dies, create three 3/3 colorless Phyrexian Golem artifact creature tokens.",
        ),
        encore::ability(
            mana("{12}"),
            "Encore {12} ({12}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::PHYREXIAN_TRINIFORM
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
