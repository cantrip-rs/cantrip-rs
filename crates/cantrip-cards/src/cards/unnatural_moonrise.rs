use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets, triggers};
use cantrip_oracle as oracle;

/// "It becomes night. Until end of turn, target creature gets +1/+0 and gains trample and 'Whenever this creature deals combat
/// damage to a player, draw a card.'" (CR 732.1, 611.2a.) With its one target illegal the spell doesn't resolve, and it does not
/// become night either (CR 608.2b).
fn unnatural_moonrise(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.become_night()?;
    g.end_sentence();
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    instruction(g, |g| {
        cantrip_mechanics::pump(g, item.object, creature, 1, 0);
        cantrip_mechanics::trample_until_end_of_turn(g, item.object, creature);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(card, 0)), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], unnatural_moonrise),
    ways: &[flashback::way(cost("{2}{R}{G}"), "Flashback {2}{R}{G}")],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature deals combat damage to a player, draw a card.",
    )],
    ..oracle::UNNATURAL_MOONRISE
};
