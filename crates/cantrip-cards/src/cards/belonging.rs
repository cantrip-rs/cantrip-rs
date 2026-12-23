use cantrip_api::*;
use cantrip_mechanics::tokens::{self, SHAPESHIFTER};
use cantrip_mechanics::{encore, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create three 1/1 colorless Shapeshifter creature tokens with changeling" (CR 603.6a, 111.1, 701.7a):
/// three, all made at once under its controller. An encore token entering makes three of its own.
fn make_three_shapeshifters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SHAPESHIFTER, 3).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            make_three_shapeshifters,
            "When this creature enters, create three 1/1 colorless Shapeshifter creature tokens with changeling. (They're every creature type.)",
        ),
        encore::ability(
            mana("{6}{W}{W}"),
            "Encore {6}{W}{W} ({6}{W}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::BELONGING
};

pub static EXTRA: &[&CardDef] = &[&SHAPESHIFTER];
