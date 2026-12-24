use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "For each opponent, ... target creature that player controls" (CR 601.2c): exactly one creature of every opponent. Where one of them has none
/// to target, the whole ability is removed from the stack (CR 603.3d).
const A_CREATURE_OF_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.between(1, TargetSpec::EACH_OPPONENT);

/// "Those creatures gain menace until end of turn" (CR 611.2c): the creatures of the batch still on the battlefield as this resolves.
fn those_creatures_gain_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = g.event_objects(item).to_vec();
    instruction(g, |g| {
        for creature in creatures {
            if g.is_on_battlefield(creature) {
                effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Menace);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            goad::goad_targets,
            "When this creature enters, for each opponent, goad target creature that player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)",
        )
        .targets(&[A_CREATURE_OF_EACH_OPPONENT]),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::creature_attacks_one_of_your_opponents),
            those_creatures_gain_menace,
            "Whenever one or more creatures attack one of your opponents, those creatures gain menace until end of turn.",
        )
        .once_per_batch()
        .batch_by_data(),
    ],
    ..oracle::FRENZIED_GORESPAWN
};
