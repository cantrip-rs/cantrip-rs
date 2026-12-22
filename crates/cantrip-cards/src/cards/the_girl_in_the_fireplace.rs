use cantrip_api::*;
use cantrip_mechanics::{delayed, statics, time_travel::time_travel, tokens, triggers, vanishing};
use cantrip_oracle as oracle;

fn dealt_to_this(_: &dyn Query, asker: &Asker, damage: &DamageEvent) -> bool {
    damage.target == Target::Object(asker.source)
}

/// The 1/1 white Human Noble creature token with vanishing 3 and "Prevent all damage that would be dealt to this token."
/// (CR 702.63a, 615.1).
static HUMAN_NOBLE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    enters: Some(vanishing::enters::<3>),
    abilities: &[vanishing::UPKEEP, vanishing::LAST_REMOVED],
    preventions: &[PreventionDef { hint: "prevents all damage that would be dealt to this token", applies: dealt_to_this, amount: PreventionAmount::All, then: None }],
    text: "Vanishing 3 (This token enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)\nPrevent all damage that would be dealt to this token.",
    ..token!(Human Noble)
};

/// "... have horsemanship" (CR 702.31, layer 6).
fn have_horsemanship(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Horsemanship);
}

/// The 2/2 white Horse creature token with "Doctors you control have horsemanship."
static HORSE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ Subtype::Doctor as u16 }>,
        have_horsemanship,
        "Doctors you control have horsemanship.",
    )],
    text: "Doctors you control have horsemanship.",
    ..token!(Horse)
};

/// "I \u{2014} Create a 1/1 white Human Noble creature token ..." (CR 111.1).
fn create_a_human_noble(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HUMAN_NOBLE, 1)?;
    Ok(())
}

/// "II \u{2014} Create a 2/2 white Horse creature token ..." (CR 111.1).
fn create_a_horse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HORSE, 1)?;
    Ok(())
}

/// "III \u{2014} Whenever a creature you control deals combat damage to a player this turn, time travel." (CR 603.7b): once for each
/// such creature, for as long as the turn lasts, though the Saga itself is sacrificed by then.
fn time_travel_on_combat_damage_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            create_a_human_noble,
            "I \u{2014} Create a 1/1 white Human Noble creature token with vanishing 3 and \"Prevent all damage that would be dealt to this token.\"",
        ),
        chapter(2, create_a_horse, "II \u{2014} Create a 2/2 white Horse creature token with \"Doctors you control have horsemanship.\""),
        chapter(
            3,
            time_travel_on_combat_damage_this_turn,
            "III \u{2014} Whenever a creature you control deals combat damage to a player this turn, time travel.",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        time_travel,
        "Whenever a creature you control deals combat damage to a player this turn, time travel.",
    )],
    ..oracle::THE_GIRL_IN_THE_FIREPLACE
};

pub static EXTRA: &[&CardDef] = &[&HUMAN_NOBLE, &HORSE];
