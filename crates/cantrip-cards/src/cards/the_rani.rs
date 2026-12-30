use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a red Aura enchantment token named Mark of the Rani attached to another target creature" (CR 111.1, 303.4i): the token is
/// under the ability's controller, who is therefore the goader (CR 701.15b), and is not created if it could not enchant the creature.
fn create_a_mark(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mark = g.card_id(&MARK);
    g.create_token_attached(mark, item.controller, Target::Object(creature))?;
    Ok(())
}

pub static MARK: CardDef = CardDef {
    name: "Mark of the Rani",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 2>, "Enchanted creature gets +2/+2 and is goaded.")],
    goads: &[attach::attached_to_it],
    text: "Enchant creature\nEnchanted creature gets +2/+2 and is goaded.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            create_a_mark,
            "Whenever The Rani enters or attacks, create a red Aura enchantment token named Mark of the Rani attached to another target creature. That token has enchant creature and \"Enchanted creature gets +2/+2 and is goaded.\"",
        )
        .targets(&[targets::OTHER_CREATURE]),
        triggered(
            triggers::GOADED_CREATURE_DEALS_COMBAT_DAMAGE_TO_ONE_OF_YOUR_OPPONENTS,
            |g, item| tokens::investigate(g, item.controller),
            "Whenever a goaded creature deals combat damage to one of your opponents, investigate.",
        ),
    ],
    ..oracle::THE_RANI
};

pub static EXTRA: &[&CardDef] = &[&MARK, &tokens::CLUE];
