use cantrip_api::*;
use cantrip_mechanics::{mana, tokens};
use cantrip_oracle as oracle;

/// The 4/4 white Angel Warrior creature token with flying (CR 111.4).
pub static ANGEL_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Angel Warrior)
};

/// "Create two 4/4 white Angel Warrior creature tokens with flying. Non-Angel creatures you control gain indestructible until
/// your next turn." (CR 111.1, 611.2c): the creatures that are not Angels as this resolves, none that comes later. "Angel" is
/// read through this spell's words (CR 612.2).
fn call(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create(g, you, &ANGEL_WARRIOR, 2)?;
    g.end_sentence();
    let angel = g.words(item.object).subtype(Subtype::Angel);
    let creatures: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).has_subtype(angel))
        .collect();
    let until = Duration::UntilNextTurnOf(you);
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), until);
        }
    });
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    ..oracle::EMERIA_SHATTERED_SKYCLAVE
};

pub static CARD: CardDef = CardDef { spell: spell(&[], call), back: Some(&BACK), ..oracle::EMERIAS_CALL };

pub static EXTRA: &[&CardDef] = &[&ANGEL_WARRIOR];
