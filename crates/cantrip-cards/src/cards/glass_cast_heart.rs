use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "A Blood token" (the ruling of 2025-01-24): an artifact token with the subtype Blood.
fn blood_token(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    q.obj(id).token && chars.is(CardType::Artifact) && chars.has_subtype(Subtype::Blood)
}

/// Thirteen of them beside "this artifact" (CR 118.3): a Heart that is a Blood token itself is sacrificed as this artifact.
fn blood_token_besides_this(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && blood_token(q, asker, id)
}

/// "Create a Blood token." (CR 111.10g)
fn create_a_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_blood(g, item.controller)
}

/// "Create a 1/1 white and black Vampire creature token with lifelink." (CR 111.1)
fn create_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::VAMPIRE_WHITE_BLACK_LIFELINK, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Vampire) }>),
            create_a_blood,
            "Whenever one or more Vampires you control attack, create a Blood token.",
        )
        .once_per_batch(),
        ability(
            cost("{B}, {T}").and(life(1)),
            create_a_vampire,
            "{B}, {T}, Pay 1 life: Create a 1/1 white and black Vampire creature token with lifelink.",
        ),
        ability(
            cost("{B}{B}, {T}").and(SACRIFICE_THIS.along_with(sacrifice(13, blood_token_besides_this))),
            effects::each_opponent_loses_life_you_gain_life::<13>,
            "{B}{B}, {T}, Sacrifice this artifact and thirteen Blood tokens: Each opponent loses 13 life and you gain 13 life.",
        ),
    ],
    ..oracle::GLASS_CAST_HEART
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD, &tokens::VAMPIRE_WHITE_BLACK_LIFELINK];
