use cantrip_api::*;
use cantrip_mechanics::{animate, effects, targets, tokens, triggers, Animation};
use cantrip_oracle as oracle;

fn create_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_blood(g, item.controller)
}

/// "A Blood token" (CR 111.10): a token with that artifact type.
fn is_blood_token(q: &dyn Query, id: ObjectId) -> bool {
    q.obj(id).token && q.chars(id).has_subtype(Subtype::Blood)
}

/// "Whenever you create a Blood token" (CR 111.2, 701.7a): once for each.
fn you_create_a_blood_token(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if is_blood_token(q, triggers::created_by(q, me.controller, event)?) { Fired::PLAIN } else { None }
}

/// "If you control five or more Blood tokens" (CR 603.4).
fn you_control_five_blood_tokens(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().filter(|&id| is_blood_token(q, id)).count() >= 5
}

fn blood_token_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.controller(id) == asker.controller && is_blood_token(q, id))
}

/// "Up to one target Blood token you control becomes a 2/2 black Bat creature with flying and haste in addition to its other types."
/// (CR 611.2a, 205.1b): with no duration it lasts, and the token keeps its types and its ability.
fn becomes_a_bat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(blood) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let bat = Animation {
        power: 2,
        toughness: 2,
        colors: Some(ColorSet::of(words.color(Color::Black))),
        types: TypeSet::NONE,
        subtypes: &[words.subtype(Subtype::Bat)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, blood, &bat, Duration::Indefinite);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        becomes_a_bat,
        "At the beginning of combat on your turn, up to one target Blood token you control becomes a 2/2 black Bat creature with flying and haste in addition to its other types.",
    )
    .targets(&[up_to_one(blood_token_you_control)])],
    ..oracle::BLOODBAT_SUMMONER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_OR_ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES,
            create_blood,
            "Whenever this creature or another nontoken creature you control dies, create a Blood token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_create_a_blood_token),
            effects::transform_self,
            "Whenever you create a Blood token, if you control five or more Blood tokens, transform this creature.",
        )
        .condition(you_control_five_blood_tokens),
    ],
    back: Some(&BACK),
    ..oracle::VOLDAREN_BLOODCASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
