use cantrip_api::*;
use cantrip_mechanics::{convert, lands, living_metal::LIVING_METAL, more_than_meets_the_eye, statics, triggers};
use cantrip_oracle as oracle;

/// Whether `id` is an attacking Human creature `asker`'s controller controls, "Human" read through the words of Goldbug's text (CR 612.2).
fn attacking_human_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.is_attacking(id) && q.controller(id) == asker.controller && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Human))
}

/// "Prevent all combat damage that would be dealt to attacking Humans you control" (CR 615.1a).
fn combat_damage_to_attacking_humans(q: &dyn Query, asker: &Asker, damage: &DamageEvent) -> bool {
    damage.combat && matches!(damage.target, Target::Object(id) if attacking_human_you_control(q, asker, id))
}

/// "Whenever Goldbug and at least one Human attack" (CR 508.1m, 508.3): Goldbug and another creature that is a Human were declared as
/// attackers together. Creatures that attack together are one player's (CR 508.1).
fn this_and_a_human_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { .. } = event else { return None };
    let human = |id: ObjectId| id != me.source && attacking_human_you_control(q, me, id);
    if q.is_attacking(me.source) && q.state().attackers.iter().any(|a| human(a.id)) { Fired::PLAIN } else { None }
}

/// "Human spells you control" (CR 113.6, 613.1f): on the stack, "Human" read through the words of Goldbug's text (CR 612.2).
fn human_spells_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::spells_of_subtype::<{ lands::sub(Subtype::Human) }>(q, source, affected, so_far) && q.state().obj(affected).controller == q.state().obj(source).controller
}

pub static BACK: CardDef = CardDef {
    statics: &[
        LIVING_METAL,
        static_ability(
            Layer::Ability,
            human_spells_you_control,
            statics::cant_be_countered,
            "Human spells you control can't be countered.",
        )
        .everywhere(),
    ],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, this_and_a_human_attack),
        convert::draw_a_card_and_convert_self,
        "Whenever Goldbug and at least one Human attack, draw a card and convert Goldbug.",
    )],
    ..oracle::GOLDBUG_SCRAPPY_SCOUT
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{W}{U}"), "More Than Meets the Eye {W}{U} (You may cast this card converted for {W}{U}.)")],
    preventions: &[PreventionDef {
        hint: "prevents all combat damage that would be dealt to attacking Humans you control",
        applies: combat_damage_to_attacking_humans,
        amount: PreventionAmount::All,
        then: None,
    }],
    abilities: &[triggered(triggers::YOU_CAST_YOUR_SECOND_SPELL, convert::convert_self, "Whenever you cast your second spell each turn, convert Goldbug.")],
    back: Some(&BACK),
    ..oracle::GOLDBUG_HUMANITYS_ALLY
};
