use cantrip_api::*;
use cantrip_mechanics::{effects, manifest, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a colorless creature spell" (CR 105.2c, 601.2i): a creature card cast face down too (CR 708.4).
fn you_cast_a_colorless_creature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).is(CardType::Creature) => triggers::colorless_spell_you_cast(q, me, event),
        _ => None,
    }
}

/// "You may turn a face-down creature you control face up" (CR 708.8, 608.2d).
fn may_turn_a_creature_face_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    effects::may_turn_one_face_up(g, item, creatures, "face-down creature")
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_colorless_creature_spell),
            manifest::controller_manifests,
            "Whenever you cast a colorless creature spell, manifest the top card of your library.",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_total_power_at_least::<6>),
            may_turn_a_creature_face_up,
            "Whenever you attack with creatures with total power 6 or greater, you may turn a face-down creature you control face up.",
        ),
    ],
    ..oracle::UGINS_MASTERY
};
