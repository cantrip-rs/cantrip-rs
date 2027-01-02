use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// The colorless Construct artifact creature token whose size is given as it is made (`tokens::create_sized`).
pub static CONSTRUCT_X_X: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Construct)
};

/// "Create an X/X colorless Construct artifact creature token, where X is that spell's mana value." (CR 111.4, 202.3, 608.2h):
/// the spell's mana value as this resolves, its X included, or as it last was on the stack if it has left (the rulings).
fn a_construct_of_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    tokens::create_sized(g, item.object, item.controller, &CONSTRUCT_X_X, (x, x), 1)?;
    Ok(())
}

/// "Activate only if you control six or more artifacts." (CR 602.5b): asked only as it is activated (the ruling).
fn six_artifacts(q: &dyn Query, asker: &Asker) -> bool {
    artifacts_you_control(q, asker.controller) >= 6
}

/// "Return all instant and sorcery cards from your graveyard to your hand." (CR 400.3): all at once.
fn return_instants_and_sorceries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g
        .state()
        .zone(Zone::graveyard(item.controller))
        .iter()
        .copied()
        .filter(|&card| {
            let chars = g.chars(card);
            chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
        })
        .collect();
    g.return_to_hand(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            a_construct_of_its_mana_value,
            "Whenever you cast an instant or sorcery spell, create an X/X colorless Construct artifact creature token, where X is that spell's mana value.",
        ),
        ability(
            cost("{3}{U}{U}").and(EXILE_THIS),
            return_instants_and_sorceries,
            "{3}{U}{U}, Exile this enchantment: Return all instant and sorcery cards from your graveyard to your hand. Activate only if you control six or more artifacts.",
        )
        .condition(six_artifacts),
    ],
    ..oracle::METALLURGIC_SUMMONINGS
};

pub static EXTRA: &[&CardDef] = &[&CONSTRUCT_X_X];
