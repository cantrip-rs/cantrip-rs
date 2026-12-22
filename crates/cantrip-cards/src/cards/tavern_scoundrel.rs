use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

fn create_two_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, false)?;
    Ok(())
}

/// "Sacrifice another permanent": any permanent but this creature.
fn another_permanent(_: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source
}

fn flip_a_coin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.flip_coin(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::COIN_FLIPPED, triggers::you_win_a_flip), create_two_treasures,
            "Whenever you win a coin flip, create two Treasure tokens. (They're artifacts with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        ability(cost("{1}").and(TAP).and(sacrifice(1, another_permanent)), flip_a_coin, "{1}, {T}, Sacrifice another permanent: Flip a coin."),
    ],
    ..oracle::TAVERN_SCOUNDREL
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
