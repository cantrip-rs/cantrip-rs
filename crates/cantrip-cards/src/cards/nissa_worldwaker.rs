use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, lands, library, select, targets};
use cantrip_oracle as oracle;

/// "... become 4/4 Elemental creatures with trample. They're still lands." (CR 613.1d, 613.1f, 613.4b): no duration is given, so it
/// lasts as long as they are on the battlefield (the ruling, CR 611.2a). One instruction for all of them (CR 611.2c).
fn become_elementals(g: &mut dyn Game, item: &StackItem, lands: &[ObjectId]) -> Result<(), Suspend> {
    let animation = Animation {
        power: 4,
        toughness: 4,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Trample]),
        ability: None,
    };
    g.one_instruction(&mut |g| {
        for &land in lands {
            animate(g, item.object, land, &animation, Duration::Indefinite);
        }
        Ok(())
    })
}

fn animate_target_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = targets::legal_objects(g, item);
    become_elementals(g, item, &lands)
}

/// "−7: Search your library for any number of basic land cards, put them onto the battlefield, then shuffle. Those lands become 4/4
/// Elemental creatures with trample. They're still lands." (CR 701.23a)
fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::ANY_NUMBER), false)?;
    g.end_sentence();
    become_elementals(g, item, &lands)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), animate_target_land, "+1: Target land you control becomes a 4/4 Elemental creature with trample. It's still a land.")
            .targets(&[targets::LAND_YOU_CONTROL]),
        ability(loyalty(1), effects::untap_targets, "+1: Untap up to four target Forests.")
            .targets(&[up_to(4, targets::permanent_of_subtype::<{ lands::sub(Subtype::Forest) }>)]),
        ability(
            loyalty(-7),
            minus_seven,
            "\u{2212}7: Search your library for any number of basic land cards, put them onto the battlefield, then shuffle. Those lands become 4/4 Elemental creatures with trample. They're still lands.",
        ),
    ],
    ..oracle::NISSA_WORLDWAKER
};
