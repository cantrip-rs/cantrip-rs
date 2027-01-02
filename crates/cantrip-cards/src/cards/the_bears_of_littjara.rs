use cantrip_api::*;
use cantrip_mechanics::{fight, lands, targets, tokens};
use cantrip_oracle as oracle;

fn create_a_shapeshifter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SHAPESHIFTER_2_2_BLUE, 1)?;
    Ok(())
}

/// "Any number of target Shapeshifter creatures you control have base power and toughness 4/4." (CR 613.4b, 611.2a): it lasts
/// indefinitely (the ruling); the targets still legal (CR 608.2b), in one instruction.
fn make_them_four_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::SetPt(4, 4), Duration::Indefinite);
        }
    });
    Ok(())
}

/// "Each creature with power 4 or greater you control deals damage equal to its power to that permanent." (CR 120.1, 120.4): all
/// at once, the powers as the ability resolves; nothing if no target was chosen or it is illegal by then (CR 608.2b).
fn big_creatures_deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).power.is_some_and(|p| p >= 4))
        .map(|id| (id, Target::Object(permanent), fight::damage_equal_to_power(g, id)))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_a_shapeshifter, "I \u{2014} Create a 2/2 blue Shapeshifter creature token with changeling."),
        chapter(2, make_them_four_four, "II \u{2014} Any number of target Shapeshifter creatures you control have base power and toughness 4/4.")
            .targets(&[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Shapeshifter) }>).between(0, TargetSpec::ANY_NUMBER)]),
        chapter(3, big_creatures_deal_damage, "III \u{2014} Choose up to one target creature or planeswalker. Each creature with power 4 or greater you control deals damage equal to its power to that permanent.")
            .targets(&[targets::CREATURE_OR_PLANESWALKER.between(0, 1)]),
    ],
    ..oracle::THE_BEARS_OF_LITTJARA
};

pub static EXTRA: &[&CardDef] = &[&tokens::SHAPESHIFTER_2_2_BLUE];
