use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_oracle as oracle;

/// "{1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon spells or activate abilities of
/// Dragons." (CR 106.1b, 106.6, 109.2): "abilities of Dragons" are those of Dragon permanents; "Dragon" is read through the
/// Orb's words (CR 612.2).
fn add_two(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let dragon = g.words(asker.source).subtype(Subtype::Dragon);
    let restriction = ManaRestriction::Subtypes(SubtypeSpells::of(dragon).or_abilities_of_permanents());
    for color in cantrip_mechanics::choose_colors(g, asker.controller, asker.source, ColorSet(0b11111), 2)? {
        g.add_restricted_mana(asker.controller, color.mana(), 1, restriction);
    }
    Ok(())
}

/// "Look at the top seven cards of your library. You may reveal a Dragon card from among them and put it into your hand. Put
/// the rest on the bottom of your library in a random order." (CR 401.4, 701.20).
fn look_for_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    library::look_at_top(g, item.controller, item.object, 7, (0, 1), true, |c| c.has_subtype(dragon), Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            cost("{1}, {T}"),
            add_by(add_two).yields_any(2).only_for(ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Dragon).or_abilities_of_permanents())),
            "{1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon spells or activate abilities of Dragons.",
        ),
        ability(
            cost("{R}, {T}").and(SACRIFICE_THIS),
            look_for_a_dragon,
            "{R}, {T}, Sacrifice this artifact: Look at the top seven cards of your library. You may reveal a Dragon card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::ORB_OF_DRAGONKIND
};
