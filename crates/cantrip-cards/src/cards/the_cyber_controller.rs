use cantrip_api::*;
use cantrip_mechanics::{face_down, statics, triggers};
use cantrip_oracle as oracle;

/// "Each opponent mills X cards. Put all creature cards milled this way onto the battlefield face down under your control. They're 2/2
/// Cyberman artifact creatures" (CR 107.3m, 701.17c-d, 708.3, 110.2a): X is the value the spell was cast with, 0 if it wasn't cast. The
/// opponents mill together, and the creature cards are found in the public zone each was milled to, and enter together.
fn convert_the_milled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    let mills: Vec<(PlayerId, u32)> = g.state().opponents(item.controller).map(|opponent| (opponent, x)).collect();
    let milled = g.mill_together(&mills).cards;
    g.end_sentence();
    let creatures: Vec<(ObjectId, PlayerId)> =
        milled.into_iter().filter(|&card| g.chars(card).is(CardType::Creature)).map(|card| (card, item.controller)).collect();
    let cyberman = g.card_id(&face_down::CYBERMAN);
    g.put_all_onto_battlefield_face_down_as(&creatures, cyberman)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        convert_the_milled,
        "When The Cyber-Controller enters, each opponent mills X cards. Put all creature cards milled this way onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_artifact_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other artifact creatures you control get +1/+1.",
    )],
    ..oracle::THE_CYBER_CONTROLLER
};

pub static EXTRA: &[&CardDef] = &[&face_down::CYBERMAN];
