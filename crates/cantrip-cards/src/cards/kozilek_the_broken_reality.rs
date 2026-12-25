use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to two target players each manifest two cards from their hands. For each card manifested this way, you draw a card" (CR
/// 101.4, 701.40a, 121.2): in turn order each target still legal chooses two cards of their hand, or as many as there are, which
/// all enter together, each under its chooser's control; then this ability's controller draws for those that did.
fn target_players_manifest_two_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let targeted: Vec<PlayerId> = (0..item.target_count as usize).filter_map(|i| targets::player(g, item, i)).collect();
    let in_turn: Vec<PlayerId> = g.state().apnap().filter(|p| targeted.contains(p)).collect();
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    players::each_in_turn(g, &in_turn, |g, player| {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        let two = choose::select(g, player, item.object, Purpose::Choose, hand, select::cards(select::as_many_as_can(2)))?;
        chosen.extend(two.into_iter().map(|card| (card, player)));
        Ok(())
    })?;
    let manifested = g.put_all_onto_battlefield_face_down_under(&chosen, FaceDown::Manifested)?.into_iter().flatten().count() as u32;
    g.end_sentence();
    effects::draw(g, item, manifested)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        target_players_manifest_two_then_draw,
        "When you cast this spell, up to two target players each manifest two cards from their hands. For each card manifested this way, you draw a card.",
    )
    .targets(&[targets::PLAYER.between(0, 2)])],
    statics: &[static_ability(Layer::PtModify, statics::other_colorless_creatures_you_control, statics::plus_pt::<3, 2>, "Other colorless creatures you control get +3/+2.")],
    ..oracle::KOZILEK_THE_BROKEN_REALITY
};
