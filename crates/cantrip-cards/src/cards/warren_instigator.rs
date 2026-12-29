use cantrip_api::*;
use cantrip_mechanics::{hand, triggers};
use cantrip_oracle as oracle;

/// "You may put a Goblin creature card from your hand onto the battlefield." (CR 608.2d): a creature card that is a Goblin, the
/// type a word of the text (CR 612); the whole hand is shown, and none may be chosen.
fn may_put_a_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Creature) && c.has_subtype(goblin))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        may_put_a_goblin,
        "Whenever this creature deals damage to an opponent, you may put a Goblin creature card from your hand onto the battlefield.",
    )],
    ..oracle::WARREN_INSTIGATOR
};
