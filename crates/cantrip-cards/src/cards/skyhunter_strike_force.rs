use cantrip_api::*;
use cantrip_mechanics::{melee, statics};
use cantrip_oracle as oracle;

/// "As long as you control your commander, other creatures you control" (CR 903.3d, 613.1f): `statics::other_creatures_you_control`,
/// and a commander you control among the battlefield permanents, owned by its controller (`Obj::commander`). One of two commanders is
/// enough (the lieutenant rulings). Read on the layer view, so the condition is judged as the layers resolve.
fn other_creatures_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && {
        let you = q.controller(source);
        q.state().battlefield().iter().any(|&id| {
            let obj = q.state().obj(id);
            obj.commander && obj.owner == you && q.controller(id) == you
        })
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[melee::TRIGGER],
    delayed: &[melee::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        other_creatures_while_you_control_your_commander,
        statics::grant_delayed_ability,
        "Lieutenant — As long as you control your commander, other creatures you control have melee.",
    )],
    ..oracle::SKYHUNTER_STRIKE_FORCE
};
