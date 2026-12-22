use cantrip_api::pay::{Act, Does, PayRule, Zones};
use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Exile the top card of your library" as a cost (CR 118.3, 601.2h by way of 602.2b): paid last, since the card isn't seen before the
/// rest is (CR 401.2), and not payable with an empty library.
static EXILE_THE_TOP: PayRule = PayRule {
    does: Does { last: true, ..Does::new(Act::Remove, Zones::LIBRARY, Zones::EXILE) },
    able: |q, p| !q.state().zone(Zone::library(p.payer())).is_empty(),
    pay: |g, p, _| {
        let Some(&top) = g.state().zone(Zone::library(p.payer())).first() else { return Ok(None) };
        Ok(Some(p.exile(g, &[top])))
    },
    words: |_, _| "Exile the top card of your library".into(),
    ..PayRule::NOTHING
};

/// "Tap target creature with flying" (CR 701.26a, 115.1).
fn creature_with_flying(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).keywords.has(Keyword::Flying))
}

fn tap_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    Ok(())
}

/// "If the exiled card is a snow land, this creature gets +1/+1 until end of turn" (CR 608.2h, 205.4g): the card this activation's cost
/// exiled (`Query::cost_objects`), as it is in exile or as it last was there.
fn grow_if_a_snow_land_was_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let snow_land = g.cost_objects(item).iter().any(|&card| g.chars(card).supertypes.snow && g.chars(card).is(CardType::Land));
    if snow_land {
        pump(g, item.object, item.object, 1, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(part(&EXILE_THE_TOP, 1)), tap_it, "{U}, Exile the top card of your library: Tap target creature with flying.")
            .targets(&[target(creature_with_flying)]),
        ability(
            cost("{U}").and(part(&EXILE_THE_TOP, 1)),
            grow_if_a_snow_land_was_exiled,
            "{U}, Exile the top card of your library: If the exiled card is a snow land, this creature gets +1/+1 until end of turn.",
        ),
    ],
    ..oracle::STORM_ELEMENTAL
};
