use cantrip_api::*;
use cantrip_mechanics::{kicker, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The 2/2 black Zombie Knight creature token with menace (CR 111.4, 702.111).
pub static ZOMBIE_KNIGHT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Menace]),
    text: "Menace",
    ..token!(Zombie Knight)
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_KNIGHT];

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{5}{B}")),
    abilities: &[triggered(THIS_ENTERS, create_eight_zombie_knights, "When Josu Vess enters, if he was kicked, create eight 2/2 black Zombie Knight creature tokens with menace.")
        .condition(kicker::was_kicked)],
    ..oracle::JOSU_VESS_LICH_KNIGHT
};

fn create_eight_zombie_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ZOMBIE_KNIGHT, 8)?;
    Ok(())
}
