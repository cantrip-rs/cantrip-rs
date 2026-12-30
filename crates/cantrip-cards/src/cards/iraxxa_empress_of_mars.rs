use cantrip_api::*;
use cantrip_mechanics::{battle_cry, tokens, triggers};
use cantrip_oracle as oracle;

static ALIEN_WARRIOR: CardDef =
    CardDef { colors: Some(ColorSet::of(Color::Red)), types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..token!(Alien Warrior) };

fn create_an_alien_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ALIEN_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        battle_cry::TRIGGER,
        triggered(
            triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
            create_an_alien_warrior,
            "Paradox — Whenever you cast a spell from anywhere other than your hand, create a 2/2 red Alien Warrior creature token.",
        ),
    ],
    ..oracle::IRAXXA_EMPRESS_OF_MARS
};

pub static EXTRA: &[&CardDef] = &[&ALIEN_WARRIOR];
