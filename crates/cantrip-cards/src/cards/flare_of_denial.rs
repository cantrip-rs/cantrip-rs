use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "A nontoken blue creature" (CR 111.1, 105.2) as the permanent the alternative cost sacrifices: a creature that is a
/// card, blue as the layers made it, the color word read through this spell's own text (CR 612).
fn nontoken_blue_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    !q.obj(id).token && chars.is(CardType::Creature) && chars.colors.has(q.words(asker.source).color(Color::Blue))
}

/// "Counter target spell." with the alternative cost "You may sacrifice a nontoken blue creature rather than pay this
/// spell's mana cost." (CR 118.9).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ways: &[way(Cost::sacrifice(1, nontoken_blue_creature), ZoneKind::Hand, "Sacrifice a nontoken blue creature")],
    ..oracle::FLARE_OF_DENIAL
};
