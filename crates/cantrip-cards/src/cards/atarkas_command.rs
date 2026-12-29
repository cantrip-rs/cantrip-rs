use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Your opponents can't gain life this turn." (CR 119.7, 611.2a): each opponent, until the turn ends; life gained before is
/// kept (the ruling).
fn opponents_cant_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for p in opponents {
            g.add_effect(item.object, item.object, EffectKind::CantGainLife(p), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Atarka's Command deals 3 damage to each opponent." (CR 120.3)
fn three_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent(g, item, 3);
    Ok(())
}

/// "Choose two —" (CR 700.2): two different modes, followed in printed order (CR 608.2c, the ruling). Putting the land is not
/// playing it (CR 305.4). The creatures are those the controller has as the last mode is carried out (CR 611.2c).
static MODAL: ModalDef = modes(&[
    mode(opponents_cant_gain_life, "Your opponents can't gain life this turn."),
    mode(three_to_each_opponent, "Atarka's Command deals 3 damage to each opponent."),
    mode(effects::may_put_a_land_from_hand, "You may put a land card from your hand onto the battlefield."),
    mode(
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Reach]).0 }>,
        "Creatures you control get +1/+1 and gain reach until end of turn.",
    ),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ATARKAS_COMMAND };
