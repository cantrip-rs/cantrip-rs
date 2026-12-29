use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, targets, triggers};
use cantrip_oracle as oracle;

/// Channel: "Put X +1/+1 counters on target land you control. It becomes a 0/0 green Spirit creature with haste. It's still a
/// land." (CR 107.3a, 611.2a). The counters are put first. The animation has no duration (CR 611.2a), so it lasts while the
/// land stays where it is, and a land with X 0 is a 0/0 creature that dies (CR 704.5f). The text names no creature type
/// beside Spirit and no card type beside Creature, so the land keeps its land type and subtypes (CR 205.1b).
fn channel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(land, CounterKind::PlusOne, item.x as i32);
    g.end_sentence();
    let animation = Animation {
        power: 0,
        toughness: 0,
        colors: Some(ColorSet::of(g.words(item.object).color(Color::Green))),
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Spirit)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::LANDFALL, effects::plus_one_counters_on_target::<1>, "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on target creature or Vehicle you control.")
            .targets(&[targets::CREATURE_OR_VEHICLE_YOU_CONTROL]),
        ability(cost("{X}{G}{G}").and(DISCARD_THIS), channel, "Channel \u{2014} {X}{G}{G}, Discard this card: Put X +1/+1 counters on target land you control. It becomes a 0/0 green Spirit creature with haste. It's still a land.")
            .targets(&[targets::LAND_YOU_CONTROL])
            .from(ZoneKind::Hand),
    ],
    ..oracle::ROARING_EARTH
};
