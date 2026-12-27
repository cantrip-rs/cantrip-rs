use cantrip_api::*;
use cantrip_mechanics::{effects, history, not_your_turn};
use cantrip_oracle as oracle;

fn black_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Black))
}

/// "Destroy all creatures that entered this turn." (CR 701.8a, 400.7): every permanent that is a creature now and entered the
/// battlefield this turn, a creature then or not, all at once.
fn destroy_the_newcomers(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| history::entered_this_turn(g.history(), id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_the_newcomers),
    ways: &[way(exile_from_hand(1, black_card), ZoneKind::Hand, "Exile a black card from your hand")
        .condition(not_your_turn)],
    ..oracle::FORCE_OF_DESPAIR
};
