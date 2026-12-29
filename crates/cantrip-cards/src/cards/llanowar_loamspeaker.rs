use cantrip_api::*;
use cantrip_mechanics::{animate, targets, Animation};
use cantrip_oracle as oracle;

/// "Target land you control becomes a 3/3 Elemental creature with haste until end of turn. It's still a land." (CR 613.1d, 613.4b,
/// 611.2a, 608.2b): its other types and abilities and its colors stay, and it is not untapped (the ruling). "Elemental" is read
/// through this creature's words (CR 612.2).
fn land_becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let subtypes = [g.words(item.object).subtype(Subtype::Elemental)];
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &subtypes,
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            TAP,
            land_becomes_creature,
            "{T}: Target land you control becomes a 3/3 Elemental creature with haste until end of turn. It's still a land. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::LAND_YOU_CONTROL]),
    ],
    ..oracle::LLANOWAR_LOAMSPEAKER
};
