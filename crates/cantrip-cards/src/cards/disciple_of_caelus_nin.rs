use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, starting with you, each player chooses up to five permanents they control. All permanents other
/// than this creature that weren't chosen this way phase out" (CR 101.4, 608.2d, 702.26a): the players choose in turn order from the
/// ability's controller, each knowing the choices before theirs, among everything they control, this creature included. Then
/// everything else but this creature phases out at once.
fn choose_five_and_phase_out_the_rest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let mut kept: Vec<ObjectId> = vec![item.object];
    for player in players {
        let theirs = g.permanents_of(player);
        let rule = select::Selection::of(select::up_to(5), &[]).called("permanent");
        kept.extend(choose::select(g, player, item.object, Purpose::Keep, theirs, rule)?);
    }
    let rest: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|id| !kept.contains(id)).collect();
    g.phase_out(&rest);
    Ok(())
}

/// "Permanents can't phase in" (CR 702.26a, 101.2): every permanent that would phase in, whoever controls it.
fn cant_phase_in(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        choose_five_and_phase_out_the_rest,
        "When this creature enters, starting with you, each player chooses up to five permanents they control. All permanents other than this creature that weren't chosen this way phase out.",
    )],
    phase_in_bans: &[cant_phase_in],
    ..oracle::DISCIPLE_OF_CAELUS_NIN
};
