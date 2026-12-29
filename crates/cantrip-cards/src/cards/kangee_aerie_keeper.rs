use cantrip_api::*;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::statics::{other_of_subtype, plus_pt_per_counter_on_this};
use cantrip_mechanics::{lands, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put X feather counters on it": the X of the kicker cost the spell was kicked with (CR 107.3m), 0 included.
fn put_x_feather_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    g.add_counters(item.object, CounterKind::Feather, x as i32);
    Ok(())
}

/// "Other Bird creatures", whoever controls them: a Bird that is no creature gets nothing.
fn other_bird_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && other_of_subtype::<{ lands::sub(Subtype::Bird) }>(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{X}{2}")),
    abilities: &[triggered(THIS_ENTERS, put_x_feather_counters, "When Kangee enters, if it was kicked, put X feather counters on it.").condition(was_kicked)],
    statics: &[static_ability(
        Layer::PtModify,
        other_bird_creatures,
        plus_pt_per_counter_on_this::<{ CounterKind::Feather as usize }, 1, 1>,
        "Other Bird creatures get +1/+1 for each feather counter on Kangee.",
    )],
    ..oracle::KANGEE_AERIE_KEEPER
};
