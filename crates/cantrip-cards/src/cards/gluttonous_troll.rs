use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "create a number of Food tokens equal to the number of opponents you have" (CR 111.10b, 603.2): one Food for each opponent,
/// counted as the ability resolves (CR 608.2h).
fn create_food_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::FOOD, opponents)?;
    Ok(())
}

/// "Another nonland permanent" (CR 109.1, 701.21a): any permanent you control that is not a land and not this creature.
fn another_nonland_permanent(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && targets::filters::nonland(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_food_for_each_opponent,
            "When this creature enters, create a number of Food tokens equal to the number of opponents you have. (Food tokens are artifacts with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
        // CR 118.3, 701.21a: the mana and the sacrifice of another nonland permanent are both paid as the ability is activated.
        ability(
            cost("{1}{G}").and(sacrifice(1, another_nonland_permanent)),
            effects::this_gets::<2, 2>,
            "{1}{G}, Sacrifice another nonland permanent: This creature gets +2/+2 until end of turn.",
        ),
    ],
    ..oracle::GLUTTONOUS_TROLL
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
