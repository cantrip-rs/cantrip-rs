use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "As this creature enters, turn all other nontoken creatures face down. (They're 2/2 creatures.)" (CR 614.1c, 708.2a): before Ixidron
/// is on the battlefield, so an ability of theirs doesn't see it enter; a creature entering together with it is not there yet (the
/// ruling). One that is face down already, or double-faced, stays as it is (CR 708.2b, 712.13). The others' new
/// timestamps are in turn order, and in each controller's order (CR 613.7m).
fn turn_the_others_face_down(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| id != entering.object && !g.obj(id).token).collect();
    let others = g.timestamp_order(&others, NewTimestamp::TurnedFaceDown)?;
    let bare = g.card_id(&intrinsic::MORPHED);
    g.turn_face_down(&others, bare);
    Ok(())
}

/// "Ixidron's power and toughness are each equal to the number of face-down creatures on the battlefield" (CR 604.3, 613.4a): whoever
/// controls them, read through the layers before this one, in every zone Ixidron is in.
fn power_and_toughness_are_face_down_creatures(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let count = q.state().battlefield().iter().filter(|&&id| q.state().obj(id).face_down && q.chars(id).is(CardType::Creature)).count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    enters: Some(turn_the_others_face_down),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_face_down_creatures,
        "Ixidron's power and toughness are each equal to the number of face-down creatures on the battlefield.",
    )
    .lost_pt(0, 0)],
    ..oracle::IXIDRON
};
