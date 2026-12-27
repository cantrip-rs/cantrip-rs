use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature with mana value X" (CR 107.3a, 202.3): X is announced before the target is chosen (`late_targets`) and
/// judged again as the spell resolves. Before it is announced, with the card still in a hand, every creature is allowed, since
/// some X would allow it.
fn creature_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    (targets::CREATURE.filter)(q, asker, t) && targets::mana_value_is_x(q, id)
}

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
    spell: spell(&[target(creature_with_mana_value_x)], bounce_and_make_faeries),
    late_targets: true,
    ..oracle::STOLEN_BY_THE_FAE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE];
