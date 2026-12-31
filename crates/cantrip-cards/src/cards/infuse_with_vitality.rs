use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gains deathtouch and 'When this creature dies, return it to the battlefield tapped under its
/// owner's control.' You gain 2 life." (CR 611.2a, 613.1f, 119.3): the quoted ability is the card's delayed ability 0.
fn infuse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.one_instruction(&mut |g| {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Deathtouch);
        delayed::first_target_gains_its_delayed_ability_until_end_of_turn(g, item)
    })?;
    g.end_sentence();
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], infuse),
    delayed: &[triggered(THIS_DIES, effects::return_it_tapped, "When this creature dies, return it to the battlefield tapped under its owner's control.")],
    ..oracle::INFUSE_WITH_VITALITY
};
