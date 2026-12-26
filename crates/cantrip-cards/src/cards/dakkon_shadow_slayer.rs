use cantrip_api::*;
use cantrip_mechanics::{effects, hand, lands_you_control, select, targets};
use cantrip_oracle as oracle;

/// "Dakkon enters with a number of loyalty counters on him equal to the number of lands you control." (CR 614.1c, 122.6a). His printed
/// loyalty is 0, so with no land he enters with none and is put into the graveyard (CR 704.5i).
fn enters_with_loyalty(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::Loyalty as usize] += lands_you_control(&*g, entering.controller) as i32;
    Ok(())
}

fn surveil_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 2)
}

/// "−6: You may put an artifact card from your hand or graveyard onto the battlefield." Nothing is targeted (CR 608.2d).
fn put_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_from_hand_or_graveyard_onto_battlefield(g, item.controller, item.object, select::ARTIFACT_CARD)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_loyalty),
    abilities: &[
        ability(loyalty(1), surveil_two, "+1: Surveil 2."),
        ability(loyalty(-3), effects::exile_first_target, "\u{2212}3: Exile target creature.").targets(&[targets::CREATURE]),
        ability(loyalty(-6), put_an_artifact, "\u{2212}6: You may put an artifact card from your hand or graveyard onto the battlefield."),
    ],
    ..oracle::DAKKON_SHADOW_SLAYER
};
