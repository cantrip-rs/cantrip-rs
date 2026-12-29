use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, up to one target land you control becomes an X/X Elemental creature with trample and
/// haste until end of turn, where X is Obuun's power. It's still a land." (CR 608.2h, 205.1b, 613.4b): X is read once, as this
/// resolves, as Obuun last existed if it has left.
fn animate_the_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let x = targets::power_or_last_known(g, item.object);
    let animation = Animation {
        power: x,
        toughness: x,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Trample, Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            animate_the_land,
            "At the beginning of combat on your turn, up to one target land you control becomes an X/X Elemental creature with trample and haste until end of turn, where X is Obuun's power. It's still a land.",
        )
        .targets(&[targets::LAND_YOU_CONTROL.optional()]),
        triggered(
            triggers::LANDFALL,
            effects::plus_one_counter_on_target,
            "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::OBUUN_MUL_DAYA_ANCESTOR
};
