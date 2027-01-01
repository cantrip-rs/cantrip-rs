use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 blue and black Zombie Wizard creature token (CR 111.4).
pub static ZOMBIE_WIZARD: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Black).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Zombie Wizard)
};

fn create_a_zombie_wizard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ZOMBIE_WIZARD, 1)?;
    Ok(())
}

/// "Target player loses X life and mills X cards, where X is the number of Zombies you control." (CR 119.3, 701.17a, 608.2h): X
/// is counted once as the ability resolves, every Zombie you control, whatever its card types, the subtype read through the text
/// (CR 612.2).
fn drain_and_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let x = permanents_with_subtype_you_control(g, item.controller, zombie) as u32;
    g.lose_life(player, x as i32);
    g.mill(player, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}{B}, {T}"), create_a_zombie_wizard, "{U}{B}, {T}: Create a 1/1 blue and black Zombie Wizard creature token."),
        ability(cost("{U}{U}{B}{B}"), drain_and_mill, "{U}{U}{B}{B}: Target player loses X life and mills X cards, where X is the number of Zombies you control.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::LICH_LORD_OF_UNX
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_WIZARD];
