use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 white Bird Soldier creature token with flying.
static BIRD_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Bird Soldier)
};

/// "Create X 1/1 white Bird Soldier creature tokens with flying, where X is the number of attacking creatures." (CR 111.1,
/// 608.2h): counted as the spell resolves, whoever controls them; none outside combat.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacking = g.state().attackers.len() as u32;
    tokens::create(g, item.controller, &BIRD_SOLDIER, attacking)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FLURRY_OF_WINGS };

pub static EXTRA: &[&CardDef] = &[&BIRD_SOLDIER];
