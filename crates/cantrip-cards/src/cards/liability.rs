use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{dying, Which};
use cantrip_oracle as oracle;

/// "Whenever a nontoken permanent is put into a player's graveyard from the battlefield" (CR 603.10a, 404.1, 111.7): any nontoken
/// permanent, this one included, as it last was on the battlefield. The ability is about the permanent's owner, because a
/// permanent goes to its owner's graveyard, whoever controlled it.
fn nontoken_permanent_put_into_a_graveyard(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let old = dying(q, source, Which::A, event, |q, old| !q.obj(old).token)?;
    Fired::about(Target::Player(q.obj(old).owner))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, nontoken_permanent_put_into_a_graveyard),
        effects::that_player_loses_life::<1>,
        "Whenever a nontoken permanent is put into a player's graveyard from the battlefield, that player loses 1 life.",
    )],
    ..oracle::LIABILITY
};
