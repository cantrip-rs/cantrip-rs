use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "A nontoken black creature" (CR 111.1, 105.2) as the permanent the alternative cost sacrifices: a creature that is a
/// card, black as the layers made it, the color word read through this spell's own text (CR 612).
fn nontoken_black_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    !q.obj(id).token && chars.is(CardType::Creature) && chars.colors.has(q.words(asker.source).color(Color::Black))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_opponent_sacrifices_a_greatest_creature_or_planeswalker),
    ways: &[way(Cost::sacrifice(1, nontoken_black_creature), ZoneKind::Hand, "Sacrifice a nontoken black creature")],
    ..oracle::FLARE_OF_MALICE
};
