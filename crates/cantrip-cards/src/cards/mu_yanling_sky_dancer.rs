use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, tokens};
use cantrip_oracle as oracle;

/// +2: "Until your next turn, up to one target creature gets -2/-0 and loses flying." (CR 611.2a, 613.1f): one instruction, its
/// effects staying if Mu Yanling leaves. A creature without flying is a legal target; flying gained later is kept (CR 613.7).
fn weaken_and_ground(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        let duration = Duration::UntilNextTurnOf(item.controller);
        g.add_effect(item.object, creature, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Flying])), duration);
        g.add_effect(item.object, creature, EffectKind::Pump(-2, 0), duration);
    });
    Ok(())
}

/// The 4/4 blue Elemental Bird creature token with flying (CR 111.4).
pub static ELEMENTAL_BIRD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Elemental Bird)
};

/// −3: "Create a 4/4 blue Elemental Bird creature token with flying." (CR 111.1)
fn create_an_elemental_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELEMENTAL_BIRD, 1)?;
    Ok(())
}

/// −8: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// The emblem gives each Island its controller controls the ability (CR 114.4, 613.1f), the Island itself the ability's source.
pub static EMBLEM: CardDef = CardDef {
    name: "Mu Yanling, Sky Dancer emblem",
    has_cost: false,
    delayed: &[ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Island) }>,
        statics::grant_delayed_ability,
        "Islands you control have '{T}: Draw a card.'",
    )],
    text: "Islands you control have '{T}: Draw a card.'",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), weaken_and_ground, "+2: Until your next turn, up to one target creature gets -2/-0 and loses flying.")
            .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-3), create_an_elemental_bird, "\u{2212}3: Create a 4/4 blue Elemental Bird creature token with flying."),
        ability(loyalty(-8), emblem, "\u{2212}8: You get an emblem with \"Islands you control have '{T}: Draw a card.'\""),
    ],
    ..oracle::MU_YANLING_SKY_DANCER
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_BIRD, &EMBLEM];
