use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target_until_leaves, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ExileForConstricting", "exile target creature an opponent controls until this creature leaves the battlefield?", "Its enters-the-battlefield trigger resolved", "Exile it", "Don't");

/// "When this creature enters, you may exile target creature an opponent controls until this creature leaves the battlefield."
/// (CR 603.6a, CR 610.3): the granted trigger is a "may", so it asks first; the exile is linked to the Sliver that has the ability,
/// not to Constricting Sliver, so the card returns when that Sliver leaves (CR 610.3). Nothing is exiled if the choice is declined.
fn exile_until_this_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may_this_card(g, item, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    exile_target_until_leaves(g, item, 0);
    Ok(())
}

/// "Sliver creatures you control have \"When this creature enters, you may exile target creature an opponent controls until
/// this creature leaves the battlefield.\"" The grant covers every Sliver creature you control, Constricting Sliver included.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::THIS_ENTERS,
        exile_until_this_leaves,
        "When this creature enters, you may exile target creature an opponent controls until this creature leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"When this creature enters, you may exile target creature an opponent controls until this creature leaves the battlefield.\"",
    )],
    ..oracle::CONSTRICTING_SLIVER
};
