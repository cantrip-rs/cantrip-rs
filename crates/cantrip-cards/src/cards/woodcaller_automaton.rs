use cantrip_api::*;
use cantrip_mechanics::{animate, targets, triggers::{if_you_cast_it, THIS_ENTERS}, Animation};
use cantrip_oracle as oracle;

/// "When this creature enters, if you cast it, untap target land you control. It becomes a Treefolk creature with haste and base power
/// and toughness equal to this creature's power and toughness. It's still a land." (CR 603.4, 613.1, 608.2h). The power and toughness
/// are read as the ability resolves, or as they last were if it has left the battlefield. The animation lasts (no duration is given).
fn untap_and_animate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let treefolk = [g.words(item.object).subtype(Subtype::Treefolk)];
    g.untap(land);
    let power = targets::power_or_last_known(g, item.object);
    let toughness = g.chars(item.object).toughness.unwrap_or(0);
    animate(
        g,
        item.object,
        land,
        &Animation {
            power,
            toughness,
            colors: None,
            types: TypeSet::NONE,
            subtypes: &treefolk,
            all_creature_types: false,
            replaces_creature_types: false,
            keywords: Keywords::of(&[Keyword::Haste]),
            ability: None,
        },
        Duration::Indefinite,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            untap_and_animate,
            "When this creature enters, if you cast it, untap target land you control. It becomes a Treefolk creature with haste and base power and toughness equal to this creature's power and toughness. It's still a land.",
        )
        .condition(if_you_cast_it)
        .targets(&[targets::LAND_YOU_CONTROL]),
    ],
    ..oracle::WOODCALLER_AUTOMATON
};
