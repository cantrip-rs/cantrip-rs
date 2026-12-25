use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature phases out. If this spell was kicked, each creature target player controls phases out instead." (CR 702.33g,
/// 702.26b): kicked, the player is the only target and the creatures they control as the spell resolves phase out together.
fn dismiss(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = if item.kicked > 0 {
        let Some(player) = targets::player(g, item, 1) else { return Ok(()) };
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect()
    } else {
        targets::object(g, item, 0).into_iter().collect()
    };
    g.phase_out(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{W}")),
    spell: spell(&[targets::CREATURE.if_paid(0, 0), targets::PLAYER.between(0, 0).if_paid(1, 1)], dismiss),
    ..oracle::GALADRIELS_DISMISSAL
};
