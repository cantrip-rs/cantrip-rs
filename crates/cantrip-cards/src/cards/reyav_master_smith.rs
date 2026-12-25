use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature you control that's enchanted or equipped attacks" (CR 508.1m, 301.5, 303.4): the attacker is one you control,
/// and it is equipped or enchanted as it is declared attacking. The attacker is the trigger's subject ("that creature").
fn enchanted_or_equipped_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. }
            if q.controller(*attacker) == me.controller && (attach::is_equipped(q, *attacker) || targets::is_enchanted(q, *attacker)) =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, enchanted_or_equipped_creature_you_control_attacks),
        effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>,
        "Whenever a creature you control that's enchanted or equipped attacks, that creature gains double strike until end of turn.",
    )],
    ..oracle::REYAV_MASTER_SMITH
};
