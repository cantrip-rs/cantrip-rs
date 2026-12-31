use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, create_a_token_then_attach_this, equip};
use cantrip_mechanics::statics::have_flying;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SacrificeEquippedToDraw",
    "sacrifice the equipped creature to draw cards equal to its power?",
    "Chosen as Foot Chopper's ability resolves",
    "Sacrifice",
    "Don't",
);

/// "Whenever equipped creature deals combat damage to a player" (CR 510.2, 603.2): the creature that dealt it is the subject.
fn equipped_creature_deals_combat_damage_to_a_player(q: &dyn Query, chopper: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(_), kind, amount, .. } if kind.is_combat() && *amount > 0 && q.attached_to(chopper) == Some(*source) => {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

/// "You may sacrifice it. If you do, draw cards equal to its power." (CR 701.21a): "it" is the creature that dealt the damage, wherever
/// this Equipment is by now, and nothing is asked if you can't sacrifice it. Its power is what it last was on the battlefield (CR
/// 608.2h), and one below zero draws nothing (CR 107.1b).
fn may_sacrifice_it_to_draw_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(it) = item.subject else { return Ok(()) };
    if !g.can_sacrifice(item.controller, it) || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let left = g.sacrifice(item.controller, &[it]);
    let Some(&creature) = left.permanents().first() else { return Ok(()) };
    g.end_sentence();
    let power = targets::power_or_last_known(g, creature).max(0) as u32;
    effects::draw(g, item, power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| create_a_token_then_attach_this(g, item, &tokens::NINJA),
            "When this Equipment enters, create a 1/1 black Ninja creature token, then attach this Equipment to it.",
        ),
        triggered(
            when(EventMask::DAMAGE, equipped_creature_deals_combat_damage_to_a_player),
            may_sacrifice_it_to_draw_its_power,
            "Whenever equipped creature deals combat damage to a player, you may sacrifice it. If you do, draw cards equal to its power.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying.")],
    ..oracle::FOOT_CHOPPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::NINJA];
