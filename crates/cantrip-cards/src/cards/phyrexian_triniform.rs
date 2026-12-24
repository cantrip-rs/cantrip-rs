use cantrip_api::*;
use cantrip_mechanics::{encore, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, create three 3/3 colorless Phyrexian Golem artifact creature tokens" (CR 603.6c, 111.1): three, all
/// made at once under its controller. An encore token dying makes three of its own.
fn create_three_golems(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOLEM, 3).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            create_three_golems,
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
