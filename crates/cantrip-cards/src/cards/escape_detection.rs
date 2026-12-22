use cantrip_api::*;
use cantrip_mechanics::{effects, freerunning, targets};
use cantrip_oracle as oracle;

/// "Return a blue creature you control to its owner's hand." (CR 118.3): the cost's filter is a blue creature.
fn blue_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// "Return target creature to its owner's hand. Draw a card." (CR 608.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ways: &[cantrip_api::way(Cost::return_to_hand(1, blue_creature), ZoneKind::Hand, "Freerunning\u{2014}Return a blue creature you control to its owner's hand")
        .condition(freerunning::assassin_dealt_combat_damage)
        .kind(WayKind::Freerunning)],
    ..oracle::ESCAPE_DETECTION
};
