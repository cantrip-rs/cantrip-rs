use cantrip_api::*;
use cantrip_mechanics::{amass, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "A creature an opponent controls is dealt excess noncombat damage" (CR 120.10): what `when_dealt_excess_damage` leaves to the card.
fn noncombat_damage_to_an_opponents_creature(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    !dealt.combat
        && matches!(dealt.target, Target::Object(id)
            if q.chars(id).is(CardType::Creature) && q.state().opponents(me.controller).any(|p| p == q.controller(id)))
}

/// "Amass Orcs X, where X is that excess damage." (CR 701.47a)
fn amass_orcs_for_the_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass::amass(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, item.data[0] as i32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_dealt_excess_damage(noncombat_damage_to_an_opponents_creature),
            amass_orcs_for_the_excess,
            "Whenever a creature an opponent controls is dealt excess noncombat damage, amass Orcs X, where X is that excess damage.",
        ),
        ability(cost("{7}{R}"), effects::damage_first_target::<7>, "{7}{R}: This enchantment deals 7 damage to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::FALL_OF_CAIR_ANDROS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
