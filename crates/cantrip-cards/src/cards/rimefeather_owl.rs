use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Rimefeather Owl's power and toughness are each equal to the number of snow permanents on the battlefield" (CR 604.3, 613.4a).
fn snow_permanents_on_the_battlefield(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let n = q.state().battlefield().iter().filter(|&&id| q.chars(id).supertypes.snow).count() as i32;
    chars.power = Some(n);
    chars.toughness = Some(n);
}

/// "Put an ice counter on target permanent" (CR 122.6, 608.2b).
fn put_an_ice_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(permanent, CounterKind::Ice, 1);
    Ok(())
}

/// "Permanents with ice counters on them" (CR 611.3a): any permanent, whoever put the counters there (the 2006-07-15 ruling).
fn has_an_ice_counter(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.state().obj(affected).counters(CounterKind::Ice) > 0
}

fn are_snow(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.supertypes.snow = true;
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            snow_permanents_on_the_battlefield,
            "Rimefeather Owl's power and toughness are each equal to the number of snow permanents on the battlefield.",
        )
        .lost_pt(0, 0),
        static_ability(Layer::Type, has_an_ice_counter, are_snow, "Permanents with ice counters on them are snow."),
    ],
    abilities: &[ability(cost("{1}{S}"), put_an_ice_counter, "{1}{S}: Put an ice counter on target permanent.").targets(&[targets::PERMANENT])],
    ..oracle::RIMEFEATHER_OWL
};
