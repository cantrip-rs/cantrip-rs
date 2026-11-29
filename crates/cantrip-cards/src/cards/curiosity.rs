use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature deals damage to an opponent" (CR 603.2, 120.2, 303.4): damage, combat or not (the ruling), dealt
/// by the creature this Aura is attached to, to a player who is an opponent of this Aura's controller - not of the creature's
/// (the rulings, CR 109.5): damage to its controller, to a creature, a planeswalker or a battle does not count. Each such event
/// is one trigger, however much damage (the ruling); zero damage is no event at all (CR 120.8, the core).
fn enchanted_creature_deals_damage_to_an_opponent(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    if let Event::Damage { source, target: Target::Player(player), .. } = event
        && q.attached_to(asker.source) == Some(*source)
        && q.state().opponents(asker.controller).any(|p| p == *player)
    {
        return Fired::about(Target::Player(*player));
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, enchanted_creature_deals_damage_to_an_opponent),
        effects::may_draw_a_card,
        "Whenever enchanted creature deals damage to an opponent, you may draw a card.",
    )],
    enchant: Some(targets::CREATURE),
    ..oracle::CURIOSITY
};
