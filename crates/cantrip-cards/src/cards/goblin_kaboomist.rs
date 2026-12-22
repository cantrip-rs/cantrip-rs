use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The colorless artifact token named Land Mine (CR 111.4): "{R}, Sacrifice this token: This token deals 2 damage to
/// target attacking creature without flying."
pub static LAND_MINE: CardDef = CardDef {
    name: "Land Mine",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(cost("{R}").and(SACRIFICE_THIS), effects::damage_first_target::<2>, "{R}, Sacrifice this token: This token deals 2 damage to target attacking creature without flying.")
        .targets(&[targets::ATTACKING_CREATURE_WITHOUT_FLYING])],
    text: "{R}, Sacrifice this token: This token deals 2 damage to target attacking creature without flying.",
    ..CardDef::BLANK
};

/// "At the beginning of your upkeep, create a colorless artifact token named Land Mine ... Then flip a coin. If you lose the flip,
/// this creature deals 2 damage to itself." The token is made first (CR 608.2c).
fn upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &LAND_MINE, 1)?;
    g.end_sentence();
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if !won {
        g.damage(item.object, Target::Object(item.object), 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, upkeep, "At the beginning of your upkeep, create a colorless artifact token named Land Mine with \"{R}, Sacrifice this token: This token deals 2 damage to target attacking creature without flying.\" Then flip a coin. If you lose the flip, this creature deals 2 damage to itself.")],
    ..oracle::GOBLIN_KABOOMIST
};

pub static EXTRA: &[&CardDef] = &[&LAND_MINE];
