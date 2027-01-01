use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{delayed, statics};
use cantrip_oracle as oracle;

/// "Whenever equipped creature deals damage to a creature" (CR 603.2, 120.2): damage of more than 0, combat or not, by the
/// creature this is attached to; one trigger for each creature dealt damage, that creature the subject.
fn equipped_creature_deals_damage_to_a_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Object(creature), amount, .. }
            if *amount > 0 && q.attached_to(me.source) == Some(*source) && q.chars(*creature).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*creature))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Exile that creature. (Exile it only if it's still on the battlefield.)"
        triggered(
            when_asked(EventMask::DAMAGE, equipped_creature_deals_damage_to_a_creature),
            delayed::exile_subject,
            "Whenever equipped creature deals damage to a creature, exile that creature.",
        ),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<5, 5>, "Equipped creature gets +5/+5.")],
    ..oracle::SWORD_OF_KALDRA
};
