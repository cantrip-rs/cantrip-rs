use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 black Zombie creature token with decayed (CR 702.147a): it can't block, and it is sacrificed at end of combat
/// after it attacks.
pub static DECAYED_ZOMBIE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Decayed]),
    text: "Decayed (This creature can't block. When it attacks, sacrifice it at end of combat.)",
    ..token!(Zombie)
};

/// "When this creature dies, create a 2/2 black Zombie creature token with decayed" (CR 111.1, 111.4): under the controller it had
/// as it died.
fn create_a_decayed_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DECAYED_ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_decayed_zombie,
        "When this creature dies, create a 2/2 black Zombie creature token with decayed.",
    )],
    ..oracle::HOBBLING_ZOMBIE
};

pub static EXTRA: &[&CardDef] = &[&DECAYED_ZOMBIE];
