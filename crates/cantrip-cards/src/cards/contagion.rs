use cantrip_api::*;
use cantrip_mechanics::{counters_divided, targets};
use cantrip_oracle as oracle;

/// A black card, read through the source's own colour words so that a text-changing effect reaches it.
fn black_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Black))
}

/// "Distribute two -2/-1 counters among one or two target creatures." The targets and their shares are fixed as the spell goes
/// on the stack, each target getting at least one (CR 601.2d); a target illegal as it resolves takes its share with it (CR 608.2b).
fn distribute_two_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_divided(g, item, CounterKind::Minus2Minus1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(1, 2)], distribute_two_counters),
    divide: Some(Divide { total: 2, reads: None }),
    // You may pay 1 life and exile a black card from your hand rather than pay this spell's mana cost (CR 118.9). The
    // spell is on the stack while its cost is paid, so the card exiled is another black card (Contagion is not in hand).
    ways: &[way(life(1).and(exile_from_hand(1, black_card)), ZoneKind::Hand, "Pay 1 life, exile a black card from your hand")],
    ..oracle::CONTAGION
};
