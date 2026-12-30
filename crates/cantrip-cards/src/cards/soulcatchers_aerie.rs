use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Bird is put into your graveyard from the battlefield" (CR 603.10a, 404.1): a permanent that was a Bird as it
/// last was on the battlefield, a token too, going to the graveyard of this enchantment's controller, who is its owner.
fn a_bird_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let bird = q.words(me.source).subtype(Subtype::Bird);
    let old = triggers::dying_into_your_graveyard(q, me, event, |q, id| q.chars(id).has_subtype(bird))?;
    Fired::about(Target::Object(old))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_bird_into_your_graveyard),
        effects::counters_on_self::<{ CounterKind::Feather as usize }, 1>,
        "Whenever a Bird is put into your graveyard from the battlefield, put a feather counter on this enchantment.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Bird) }>,
        statics::plus_pt_per_counter_on_this::<{ CounterKind::Feather as usize }, 1, 1>,
        "Bird creatures get +1/+1 for each feather counter on this enchantment.",
    )],
    ..oracle::SOULCATCHERS_AERIE
};
