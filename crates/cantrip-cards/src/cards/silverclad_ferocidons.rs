use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

fn any_permanent(_: &dyn Query, _: ObjectId) -> bool {
    true
}

/// "each opponent sacrifices a permanent of their choice" (CR 701.21a, 101.4): in turn order each opponent of the ability's
/// controller chooses, and then all of them are sacrificed at once, though this creature has already left the battlefield (CR 113.7a).
fn each_opponent_sacrifices_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, any_permanent)
}

/// Damage from several sources at once triggers it once (CR 603.2c, 510.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        each_opponent_sacrifices_a_permanent,
        "Enrage \u{2014} Whenever this creature is dealt damage, each opponent sacrifices a permanent of their choice.",
    )],
    ..oracle::SILVERCLAD_FEROCIDONS
};
