use cantrip_api::*;
use cantrip_mechanics::{animate, kicker as kicked, library, select, Animation};
use cantrip_oracle as oracle;

/// "Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle. If this spell was kicked, untap
/// all Forests put onto the battlefield this way. They become 3/3 green creatures with haste that are still lands." (CR 701.23, 205.1b,
/// 611.2c): those lands alone, for good. "Forest" and "green" are words (CR 612.2).
fn hunt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let found = library::find_to_battlefield(g, item.controller, item.object, select::forest_cards(select::up_to(2)), true)?;
    if !kicked::with_first(item) {
        return Ok(());
    }
    g.end_sentence();
    let words = g.words(item.object);
    let forest = words.subtype(Subtype::Forest);
    let forests: Vec<ObjectId> = found.into_iter().filter(|&id| g.chars(id).has_subtype(forest)).collect();
    g.untap_together(&forests);
    g.end_sentence();
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: Some(ColorSet::of(words.color(Color::Green))),
        types: TypeSet::NONE,
        subtypes: &[],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    g.one_instruction(&mut |g| {
        for &land in &forests {
            animate(g, item.object, land, &animation, Duration::Indefinite);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{G}")),
    spell: spell(&[], hunt),
    ..oracle::HUNTING_WILDS
};
