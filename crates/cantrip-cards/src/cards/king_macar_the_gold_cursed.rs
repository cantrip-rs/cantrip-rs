use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileKingMacarTarget",
    "exile the target creature?",
    "If you do, create a Gold token",
    "Exile it",
    "Don't exile",
);

/// "You may exile target creature. If you do, create a Gold token" (CR 608.2d, 111.10c): asked as the trigger resolves; the
/// Gold token is made only if the creature was exiled.
fn exile_for_gold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    if exile_target(g, item, 0) {
        tokens::create(g, item.controller, &tokens::GOLD, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        exile_for_gold,
        "Inspired — Whenever King Macar becomes untapped, you may exile target creature. If you do, create a Gold token.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KING_MACAR_THE_GOLD_CURSED
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOLD];
