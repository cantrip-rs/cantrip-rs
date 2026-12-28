use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap another target creature and put a stun counter on it. This creature becomes a copy of that creature for as long as that
/// creature remains tapped." The creature is tapped and gets its stun counter (CR 701.26a, 122.1d) as the ability resolves, and
/// then Zygon copies its copiable values (CR 707.2, 611.2b). The creature is the effect's source, so the lasting condition below
/// tracks it, not Zygon. With the creature gone as the ability resolves (CR 608.2b) nothing happens.
fn tap_stun_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::tap_and_stun::<1>(g, item)?;
    g.end_sentence();
    let values = g.copiable_values(creature);
    g.become_copy(creature, item.object, values, values, Duration::AsLongAs(g.card_id(&CARD), 0));
    Ok(())
}

/// "For as long as that creature remains tapped" (CR 611.2b): the creature is the effect's source, still on the battlefield and
/// tapped. One that has left, or untapped (a stun counter keeps it tapped one untap step), ends the copy.
fn holds(q: &dyn Query, e: &ContinuousEffect) -> bool {
    let creature = e.source;
    is_live(q, creature) && q.is_on_battlefield(creature) && q.obj(creature).tapped
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}"),
        tap_stun_and_copy,
        "Body-print \u{2014} {2}{U}: Tap another target creature and put a stun counter on it. This creature becomes a copy of that creature for as long as that creature remains tapped. Activate only as a sorcery. (If a permanent with a stun counter would become untapped, remove one from it instead.)",
    )
    .targets(&[targets::OTHER_CREATURE])
    .sorcery_speed()],
    lasting: &[Lasting { text: "{source} remains tapped", holds }],
    ..oracle::ZYGON_INFILTRATOR
};
