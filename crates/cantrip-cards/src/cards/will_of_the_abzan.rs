use cantrip_api::*;
use cantrip_mechanics::{commander, effects, greatest_power, targets};
use cantrip_oracle as oracle;

/// "Any number of target opponents each sacrifice a creature with the greatest power among creatures that player controls and lose 3
/// life." (CR 101.4, 608.2b-c): the opponents still legal choose in turn order from the active player, among the creatures tied for
/// their own greatest power, and all are sacrificed together; then each of them loses 3 life, one with no creature too.
fn opponents_sacrifice_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = targets::legal_players(g, item);
    let players: Vec<PlayerId> = g.state().apnap().filter(|p| chosen.contains(p)).collect();
    greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &players)?;
    let losses: Vec<(PlayerId, i32)> = players.into_iter().map(|p| (p, 3)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 601.2b, 700.2): both are done in
/// the order printed (CR 608.2c), each with its own targets (CR 700.2c).
static MODAL: ModalDef = modes(&[
    mode(
        opponents_sacrifice_and_lose_life,
        "Any number of target opponents each sacrifice a creature with the greatest power among creatures that player controls and lose 3 life.",
    )
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::OPPONENT }]),
    mode(effects::return_first_target_to_battlefield, "Return target creature card from your graveyard to the battlefield.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::WILL_OF_THE_ABZAN };
