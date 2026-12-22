use cantrip_api::*;
use cantrip_mechanics::{effects, select, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Choose target artifact card in your graveyard. You may sacrifice an artifact. If you do, return the chosen card to the
/// battlefield." The target is chosen as the ability goes on the stack, the sacrifice as it resolves (CR 608.2d, 701.21a); with
/// the chosen card gone from the graveyard the ability does not resolve at all (CR 608.2b), so nothing is offered. The artifact
/// sacrificed is not the chosen card, which is in a graveyard.
fn sacrifice_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::artifact_cards(select::up_to(1)))?.is_empty() {
        effects::return_first_target_to_battlefield(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_is_greatest_mana_value_among_type_you_control::<{ CardType::Artifact as u8 }>,
        "Daretti's power is equal to the greatest mana value among artifacts you control.",
    )
    .lost_pt(0, 5)],
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        sacrifice_to_return,
        "Whenever Daretti enters or attacks, choose target artifact card in your graveyard. You may sacrifice an artifact. If you do, return the chosen card to the battlefield.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::DARETTI_ROCKETEER_ENGINEER
};
