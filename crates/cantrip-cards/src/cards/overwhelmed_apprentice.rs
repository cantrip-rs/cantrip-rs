use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent mills two cards. Then you scry 2." (CR 701.17a, 701.22a, 608.2c): every opponent mills two
/// together, then the controller scries two, as one ability in printed order. An opponent with fewer than two cards mills what it has.
fn each_opponent_mills_two_then_you_scry_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_mills::<2>(g, item)?;
    g.end_sentence();
    effects::scry_two(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_opponent_mills_two_then_you_scry_two,
        "When this creature enters, each opponent mills two cards. Then you scry 2.",
    )],
    ..oracle::OVERWHELMED_APPRENTICE
};
