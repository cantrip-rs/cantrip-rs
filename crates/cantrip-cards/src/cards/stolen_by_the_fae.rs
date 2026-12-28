use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Return target creature with mana value X to its owner's hand. You create X 1/1 blue Faerie creature tokens with flying."
/// (CR 111.1, 608.2b): an illegal target stops the whole spell, tokens and all.
fn bounce_and_make_faeries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[creature]);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::FAERIE, item.x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_MANA_VALUE_X], bounce_and_make_faeries),
    late_targets: true,
    ..oracle::STOLEN_BY_THE_FAE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE];
