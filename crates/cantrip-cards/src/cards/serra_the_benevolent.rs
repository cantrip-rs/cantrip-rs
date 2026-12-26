use cantrip_api::*;
use cantrip_mechanics::replacements::DAMAGE_LEAVES_YOU_AT_1_WHILE_YOU_CONTROL_A_CREATURE;
use cantrip_mechanics::{pump, tokens};
use cantrip_oracle as oracle;

/// "Creatures you control with flying get +1/+1 until end of turn." (CR 611.2c): the creatures with flying as it resolves; one that
/// loses flying keeps the bonus and one that gains it later gets none.
fn flyers_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let flyers: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).keywords.has(Keyword::Flying))
        .collect();
    instruction(g, |g| {
        for flyer in flyers {
            pump(g, item.object, flyer, 1, 1);
        }
    });
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Serra the Benevolent emblem",
    has_cost: false,
    replacements: &[DAMAGE_LEAVES_YOU_AT_1_WHILE_YOU_CONTROL_A_CREATURE],
    text: "If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), flyers_grow, "+2: Creatures you control with flying get +1/+1 until end of turn."),
        ability(loyalty(-3), tokens::create_an_angel, "\u{2212}3: Create a 4/4 white Angel creature token with flying and vigilance."),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead.\"",
        ),
    ],
    ..oracle::SERRA_THE_BENEVOLENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL, &EMBLEM];
