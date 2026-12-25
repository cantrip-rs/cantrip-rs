use cantrip_api::*;
use cantrip_mechanics::{damage_divided, delayed, history, populate, targets, triggers};
use cantrip_oracle as oracle;

/// The total to divide as the spell is cast (CR 601.2d): X.
fn ghireds_belligerence_deals_x_divided_total(_: &dyn Query, _: &Asker, x: u32) -> u32 {
    x
}

/// "Ghired's Belligerence deals X damage divided as you choose among any number of target creatures. Whenever a creature dealt
/// damage this way dies this turn, populate." The creatures it dealt damage to are read from the damage events (a prevented
/// one names none, CR 615), and each is watched for dying this turn (CR 603.7b, 603.7d-e): the populate is the delayed ability.
fn ghireds_belligerence_deals_x_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_divided(g, item);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    for creature in dealt {
        delayed::this_turn_watching(g, item, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], ghireds_belligerence_deals_x_damage),
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: Some(ghireds_belligerence_deals_x_divided_total) }),
    delayed: &[triggered(
        triggers::THIS_DIES,
        populate::populate,
        "Whenever a creature dealt damage this way dies this turn, populate. (Create a token that's a copy of a creature token you control.)",
    )],
    ..oracle::GHIREDS_BELLIGERENCE
};
