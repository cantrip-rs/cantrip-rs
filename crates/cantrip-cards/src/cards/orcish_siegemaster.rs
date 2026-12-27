use cantrip_api::*;
use cantrip_mechanics::{greatest_power, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Other Orcs and Goblins you control" (CR 613.1f): `your_of_subtype` for either, without the source.
fn other_orcs_and_goblins(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source
        && (statics::your_of_subtype::<{ lands::sub(Subtype::Orc) }>(q, source, affected, so_far)
            || statics::your_of_subtype::<{ lands::sub(Subtype::Goblin) }>(q, source, affected, so_far))
}

/// "It gets +X/+0 until end of turn, where X is the greatest power among creatures you control" (CR 608.2h): counted once, as
/// the ability resolves, the creature itself included; a negative greatest power is 0 (CR 107.1b).
fn gets_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_power::among_creatures_you_control(g, item.controller).max(0);
    cantrip_mechanics::pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_orcs_and_goblins, statics::have_trample, "Other Orcs and Goblins you control have trample.")],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        gets_greatest_power,
        "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among creatures you control.",
    )],
    ..oracle::ORCISH_SIEGEMASTER
};
