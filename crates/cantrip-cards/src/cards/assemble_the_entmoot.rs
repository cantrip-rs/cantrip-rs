use cantrip_api::*;
use cantrip_mechanics::statics::{have_reach, your_creatures};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The green Treefolk token of Assemble the Entmoot, with no printed keywords: its reach comes from the reach counter put on it,
/// not from its text, so it keeps reach only while that counter is there. Sized as it is made (`make_treefolk`).
pub static GREEN_TREEFOLK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Treefolk)
};

/// "Create three tapped X/X green Treefolk creature tokens, where X is the amount of life you gained this turn. Put a reach
/// counter on each of them." X is counted once, as the ability resolves (CR 608.2h), and is the size the tokens are made with (CR
/// 111.3), green and Treefolk in the words of the Entmoot's text as it is (CR 612.2a, 612.4). With no life gained they are 0/0 and die (CR 704.5f).
fn make_treefolk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.history().life_gained(item.controller) as i32;
    let treefolk = tokens::sized_values(g, item.object, &GREEN_TREEFOLK, (x, x));
    let created = g.create_token_copies_tapped(treefolk, item.controller, 3, true)?;
    effects::counters_on_each(g, &created, CounterKind::Reach, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        make_treefolk,
        "Sacrifice this enchantment: Create three tapped X/X green Treefolk creature tokens, where X is the amount of life you gained this turn. Put a reach counter on each of them.",
    )],
    statics: &[static_ability(Layer::Ability, your_creatures, have_reach, "Creatures you control have reach.")],
    ..oracle::ASSEMBLE_THE_ENTMOOT
};

pub static EXTRA: &[&CardDef] = &[&GREEN_TREEFOLK];
