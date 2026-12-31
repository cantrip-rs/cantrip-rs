use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target nonland permanent loses all abilities and becomes your choice of a blue Frog creature with base
/// power and toughness 1/1 or a blue Octopus creature with base power and toughness 4/4." The choice is made as it resolves
/// (CR 608.2d, the ruling), so not for a target that is no longer legal (CR 608.2b).
fn transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(_) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    let (kind, power, toughness) = if choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0 {
        (Subtype::Frog, 1, 1)
    } else {
        (Subtype::Octopus, 4, 4)
    };
    effects::loses_all_abilities_and_becomes_a_creature_until_end_of_turn(g, item, 0, Color::Blue, kind, power, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], transform),
    labels: &["Blue Frog 1/1", "Blue Octopus 4/4"],
    ..oracle::MERCURIAL_TRANSFORMATION
};
