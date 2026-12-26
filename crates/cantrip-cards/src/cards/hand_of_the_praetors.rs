use cantrip_api::*;
use cantrip_mechanics::{poison, statics, targets};
use cantrip_oracle as oracle;

/// "Other creatures you control with infect get +1/+1" (CR 613.4c): infect that an effect grants counts, as layer 6 has
/// been applied by then.
fn other_creatures_you_control_with_infect(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.has(Keyword::Infect) && statics::other_creatures_you_control(q, source, affected, so_far)
}

/// "Whenever you cast a creature spell with infect, target player gets a poison counter" (CR 603.2): the spell is the one cast
/// (CR 601.2a); the trigger reads its keywords as it is cast.
fn you_cast_a_creature_spell_with_infect(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Creature) && q.chars(*spell).has(Keyword::Infect) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_infect),
        poison::target_player_gets::<1>,
        "Whenever you cast a creature spell with infect, target player gets a poison counter.",
    )
    .targets(&[targets::PLAYER])],
    statics: &[static_ability(Layer::PtModify, other_creatures_you_control_with_infect, statics::plus_pt::<1, 1>, "Other creatures you control with infect get +1/+1.")],
    ..oracle::HAND_OF_THE_PRAETORS
};
