use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static KNIGHT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(1),
    ..token!(Knight)
};

/// "Create a 3/1 red Knight creature token. Then if you're the monarch, this enchantment deals X damage to each opponent, where X is
/// the number of creatures you control." (CR 608.2c, 120.3): the monarch and X are read once the Knight is there, which X counts.
fn create_a_knight_then_damage_each_opponent_if_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KNIGHT, 1)?;
    if g.state().player(item.controller).monarch {
        let x = creatures_you_control(g, item.controller) as u32;
        effects::damage_each_opponent(g, item, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(
            triggers::YOUR_UPKEEP,
            create_a_knight_then_damage_each_opponent_if_monarch,
            "At the beginning of your upkeep, create a 3/1 red Knight creature token. Then if you're the monarch, this enchantment deals X damage to each opponent, where X is the number of creatures you control.",
        ),
    ],
    ..oracle::COURT_OF_EMBERETH
};

pub static EXTRA: &[&CardDef] = &[&KNIGHT];
