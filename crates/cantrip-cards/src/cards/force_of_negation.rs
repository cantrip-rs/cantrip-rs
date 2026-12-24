use cantrip_api::*;
use cantrip_mechanics::{not_your_turn, targets};
use cantrip_oracle as oracle;

fn blue_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// Counter target noncreature spell. If it is countered this way, exile it instead of putting it into its owner's
/// graveyard.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = targets::object(g, item, 0) {
        g.counter_to(spell, CounterTo::Exile);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effect),
    ways: &[way(exile_from_hand(1, blue_card), ZoneKind::Hand, "Exile a blue card from your hand")
        .condition(not_your_turn)],
    ..oracle::FORCE_OF_NEGATION
};
