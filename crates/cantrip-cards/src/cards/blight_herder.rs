use cantrip_api::*;
use cantrip_mechanics::{processors, tokens, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "You may put two cards your opponents own from exile into their owners' graveyards. If you do, create three 1/1 colorless Eldrazi
/// Scion creature tokens" (CR 608.2d): both or neither, face-down cards among them (CR 406.4, `processors::may_process_cards`).
fn may_process_two_cards_for_three_scions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if processors::may_process_cards(g, item, 2)? {
        g.end_sentence();
        tokens::create_eldrazi_scions::<3>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CAST_THIS_SPELL,
        may_process_two_cards_for_three_scions,
        "When you cast this spell, you may put two cards your opponents own from exile into their owners' graveyards. If you do, create three 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::BLIGHT_HERDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
