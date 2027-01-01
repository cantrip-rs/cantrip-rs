use cantrip_api::*;
use cantrip_mechanics::{Animation, animate};
use cantrip_oracle as oracle;

/// "Until your next turn, all lands you control become 2/2 Elemental creatures with reach, indestructible, and haste. They're
/// still lands." (CR 611.2c, 613.1d, 613.4b): the lands are fixed as the spell resolves, and all change together.
fn awaken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let lands: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let elemental = Animation {
        power: 2,
        toughness: 2,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Reach, Keyword::Indestructible, Keyword::Haste]),
        ability: None,
    };
    g.one_instruction(&mut |g| {
        for &land in &lands {
            animate(g, item.object, land, &elemental, Duration::UntilNextTurnOf(you));
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef { spell: spell(&[], awaken), ..oracle::SYLVAN_AWAKENING };
