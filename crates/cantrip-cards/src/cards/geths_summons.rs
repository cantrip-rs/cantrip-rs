use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "For each opponent who has three or more poison counters as you cast this spell, ... up to one target creature card from that
/// player's graveyard" (CR 601.2c): the slot's opponent is asked for its poison counters only while the spell is being cast. Once it
/// is cast (CR 601.2i) the target stays one whatever becomes of the counters.
fn creature_card_in_a_corrupted_opponents_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::UP_TO_ONE_CREATURE_CARD_IN_EACH_OPPONENTS_GRAVEYARD.filter)(q, asker, t)
        && (q.history().cast_of(asker.source).is_some() || q.slot_opponent().is_some_and(|p| q.state().player(p).poison() >= 3))
}

const FOR_EACH_CORRUPTED_OPPONENT: TargetSpec = TargetSpec {
    filter: creature_card_in_a_corrupted_opponents_graveyard,
    ..targets::UP_TO_ONE_CREATURE_CARD_IN_EACH_OPPONENTS_GRAVEYARD
}
.labelled("Creature card in {player}'s graveyard");

/// Your own card returns first, then the opponents' cards enter together under your control (CR 608.2c, 110.2a), each while it is
/// still a legal target (CR 608.2b).
fn return_yours_then_put_theirs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (yours, theirs): (Vec<ObjectId>, Vec<ObjectId>) = targets::legal_objects(g, item).into_iter().partition(|&card| g.obj(card).owner == you);
    for card in yours {
        g.put_onto_battlefield(card, you, false)?;
    }
    g.end_sentence();
    let entering: Vec<(ObjectId, PlayerId)> = theirs.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional().labelled("Creature card in your graveyard"),
            FOR_EACH_CORRUPTED_OPPONENT,
        ],
        return_yours_then_put_theirs,
    ),
    ..oracle::GETHS_SUMMONS
};
