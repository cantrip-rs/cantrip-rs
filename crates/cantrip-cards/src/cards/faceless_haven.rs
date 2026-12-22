use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This land becomes a 4/3 creature with vigilance and all creature types until end of turn. It's still a land." The Creature
/// type and every creature type are added (CR 205.1b, 205.3m), vigilance is granted, and the base power and toughness are set.
/// It lasts until the cleanup step (CR 611.2a, 514.2). The land keeps its
/// land type and its own mana ability, and it is colorless, since no color is named.
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let animation = Animation {
        power: 4,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[],
        all_creature_types: true,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Vigilance]),
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{S}{S}{S}"), becomes_creature, "{S}{S}{S}: This land becomes a 4/3 creature with vigilance and all creature types until end of turn. It's still a land."),
    ],
    ..oracle::FACELESS_HAVEN
};
