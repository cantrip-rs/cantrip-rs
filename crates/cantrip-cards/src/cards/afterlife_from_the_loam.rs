use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// A creature card in the graveyard of the opponent whose slot (`TargetSpec::EACH_OPPONENT`) is being chosen or checked.
fn creature_card_in_the_slots_opponents_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!((t, q.slot_opponent()), (Target::Object(id), Some(opponent))
        if targets::card_in_graveyard(q, t, &[CardType::Creature]) && q.obj(id).zone == Zone::graveyard(opponent))
}

/// "For each player, choose up to one target creature card in that player's graveyard" (CR 601.2c, 115.1): one slot for you, and one for
/// each opponent.
const FOR_YOU: TargetSpec = targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional().labelled("Creature card in your graveyard");
const FOR_EACH_OPPONENT: TargetSpec =
    target(creature_card_in_the_slots_opponents_graveyard).between(0, TargetSpec::EACH_OPPONENT).labelled("Creature card in {player}'s graveyard");

/// "They're Zombies in addition to their other types" (CR 614.12, 205.1b): each enters as one.
static AS_A_ZOMBIE: EntersAs = EntersAs { subtypes: &[Subtype::Zombie], ..EntersAs::NONE };

/// "Put those cards onto the battlefield under your control" (CR 110.2a, 608.2b): those still there, all at once.
fn put_them_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = targets::legal_objects(g, item).into_iter().map(|card| (card, item.controller)).collect();
    g.put_all_onto_battlefield_becoming(&cards, item, &AS_A_ZOMBIE, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[FOR_YOU, FOR_EACH_OPPONENT], put_them_onto_the_battlefield),
    ..oracle::AFTERLIFE_FROM_THE_LOAM
};
