use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "For each opponent, exile up to one target nonland permanent that player controls" (CR 601.2c, 115.1): a slot for each
/// opponent. They are exiled with this creature (CR 607.2a), for its activated ability.
const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT.labelled("Nonland permanent {player} controls to exile");

/// "Target card with mana value X exiled with this creature" (CR 607.2a, 107.3a, 202.3): a card the first ability exiled, whose
/// mana value is the X announced for this activation (`targets_after_x`, CR 601.2b-c), judged again on resolution (CR 608.2b).
fn exiled_with_this_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    q.exiled_with(q.linked_to(asker)).contains(&id) && targets::mana_value_is_x(q, id)
}

/// "... exile up to one target nonland permanent that player controls until this creature leaves the battlefield" (CR
/// 610.3): the targets still legal when it resolves are exiled together, with this creature (CR 607.2a), and return when it
/// leaves; nothing is exiled if it has already left (CR 610.3b).
fn exile_until_it_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = targets::legal_objects(g, item);
    g.exile_with(&objects, g.linked(item), true);
    Ok(())
}

/// "Put target card with mana value X exiled with this creature into its owner's graveyard. You gain X life." (CR 400.3,
/// 119.3, 608.2b): two sentences, so the card is put there, then the life is gained. If the target is no longer legal, the
/// ability does not resolve and no life is gained.
fn put_into_graveyard_and_gain_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_into_graveyard(&[card]);
    effects::gain_life(g, item, item.x as i32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_until_it_leaves,
            "When this creature enters, for each opponent, exile up to one target nonland permanent that player controls until this creature leaves the battlefield.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        ability(
            cost("{X}{W}"),
            put_into_graveyard_and_gain_x_life,
            "{X}{W}: Put target card with mana value X exiled with this creature into its owner's graveyard. You gain X life.",
        )
        .targets(&[target(exiled_with_this_with_mana_value_x)])
        .targets_after_x(),
    ],
    ..oracle::BRONZEBEAK_FORAGERS
};
