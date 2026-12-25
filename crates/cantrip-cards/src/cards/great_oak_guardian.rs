use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Creatures target player controls get +2/+2 until end of turn. Untap them." (CR 611.2c): the creatures that player controls as
/// it resolves, and no creature that enters later; "them" is exactly those. Nothing at all if the player is no longer a legal
/// target (CR 608.2b).
fn team_pump_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else {
        return Ok(());
    };
    let creatures: Vec<ObjectId> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 2, 2);
        }
    });
    g.end_sentence();
    g.untap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        team_pump_and_untap,
        "When this creature enters, creatures target player controls get +2/+2 until end of turn. Untap them.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::GREAT_OAK_GUARDIAN
};
