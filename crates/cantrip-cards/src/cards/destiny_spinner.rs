use cantrip_api::*;
use cantrip_mechanics::statics::{cant_be_countered, your_spells_of_types};
use cantrip_mechanics::{Animation, animate, targets};
use cantrip_oracle as oracle;

/// "Creature and enchantment spells you control": a spell that is either.
const CREATURE_OR_ENCHANTMENT: u16 = TypeSet::of(&[CardType::Creature, CardType::Enchantment]).0;

/// "Target land you control becomes an X/X Elemental creature with trample and haste until end of turn, where X is the number
/// of enchantments you control. It's still a land." (CR 613.1d, 613.4b, 608.2h): X is counted as this resolves and stays (the
/// rulings), Destiny Spinner itself counting while you control it. The creature type is a word of this card's text (CR 612.2).
fn land_becomes_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Enchantment)).count() as i32;
    let elemental = g.words(item.object).subtype(Subtype::Elemental);
    animate(g, item.object, land, &Animation {
        power: x,
        toughness: x,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[elemental],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Trample, Keyword::Haste]),
        ability: None,
    }, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_spells_of_types::<CREATURE_OR_ENCHANTMENT>,
        cant_be_countered,
        "Creature and enchantment spells you control can't be countered.",
    )
    .everywhere()],
    abilities: &[ability(
        cost("{3}{G}"),
        land_becomes_an_elemental,
        "{3}{G}: Target land you control becomes an X/X Elemental creature with trample and haste until end of turn, where X is the number of enchantments you control. It's still a land.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::DESTINY_SPINNER
};
