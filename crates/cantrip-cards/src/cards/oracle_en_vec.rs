use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, your_turn};
use cantrip_oracle as oracle;

/// Numbers in `lasting_rules`.
const OTHERS_CANT_ATTACK: u8 = 0;
const CHOSEN_ATTACK: u8 = 1;

/// The choices `source`'s ability made that still last: each the player who chose and the creatures they chose. Each resolution
/// makes one rule about its player and then one about each creature chosen, one after another, so a creature belongs to the last
/// player named before it.
fn choices(q: &dyn Query, source: ObjectId) -> Vec<(PlayerId, Vec<ObjectId>)> {
    let card = q.card_id(&CARD);
    let mut choices: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    for effect in q.state().effects.iter().filter(|e| e.source == source) {
        match effect.kind {
            EffectKind::LastingRule { card: c, about: Target::Player(player), .. } if c == card => choices.push((player, Vec::new())),
            EffectKind::LastingRule { card: c, about: Target::Object(creature), .. } if c == card => {
                if let Some((_, chosen)) = choices.last_mut() {
                    chosen.push(creature);
                }
            }
            _ => {}
        }
    }
    choices
}

/// "Other creatures can't attack" (CR 508.1c, 611.2c): every creature not chosen, one that arrives later included, during the turn of
/// the player who chose.
fn others(q: &dyn Query, asker: &Asker, about: Target, id: ObjectId) -> bool {
    let active = q.state().turn.active;
    about == Target::Player(active) && choices(q, asker.source).iter().any(|(player, chosen)| *player == active && !chosen.contains(&id))
}

/// "The chosen creatures attack if able" (CR 508.1d): the creature the rule is about, during the turn of the player who chose it.
fn chosen(q: &dyn Query, asker: &Asker, about: Target, id: ObjectId) -> bool {
    let active = q.state().turn.active;
    about == Target::Object(id) && choices(q, asker.source).iter().any(|(player, chosen)| *player == active && chosen.contains(&id))
}

/// "Target opponent chooses any number of creatures they control. During that player's next turn, the chosen creatures attack if able,
/// and other creatures can't attack. At the beginning of that turn's end step, destroy each of the chosen creatures that didn't
/// attack this turn" (CR 608.2d, 611.2a, 603.7): the choice, none being one, is made as the ability resolves. The rules last to the end of that
/// turn, whatever becomes of this creature.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::select(g, player, item.object, Purpose::Choose, creatures, select::creature_permanents(select::ANY_NUMBER))?;
    g.end_sentence();
    instruction(g, |g| {
        let duration = Duration::EndOfNextTurnOf(player);
        g.add_lasting_rule(item, OTHERS_CANT_ATTACK, Target::Player(player), duration);
        for &creature in &chosen {
            g.add_lasting_rule(item, CHOSEN_ATTACK, Target::Object(creature), duration);
        }
    });
    g.end_sentence();
    let after = g.state().turn.number;
    g.delayed_trigger_about(
        DelayedWhen::NextTurnStep { step: Step::End, player, after },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &chosen,
    );
    Ok(())
}

/// "Destroy each of the chosen creatures that didn't attack this turn" (CR 508.1, 701.8a): those declared as attackers are spared, the rest
/// are destroyed at once.
fn destroy_those_that_didnt_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let idle: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&id| !g.attacked_this_turn(id)).collect();
    g.destroy_all(&idle);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effect,
        "{T}: Target opponent chooses any number of creatures they control. During that player's next turn, the chosen creatures attack if able, and other creatures can't attack. At the beginning of that turn's end step, destroy each of the chosen creatures that didn't attack this turn. Activate only during your turn.",
    )
    .targets(&[targets::OPPONENT])
    .condition(your_turn)],
    lasting_rules: &[
        LastingRule {
            text: "During that player's next turn, the chosen creatures attack if able, and other creatures can't attack.",
            rule: LastingRuleKind::CantAttack,
            applies: others,
        },
        LastingRule {
            text: "During that player's next turn, the chosen creatures attack if able, and other creatures can't attack.",
            rule: LastingRuleKind::MustAttack,
            applies: chosen,
        },
    ],
    delayed: &[delayed_trigger(
        destroy_those_that_didnt_attack,
        "At the beginning of that turn's end step, destroy each of the chosen creatures that didn't attack this turn.",
    )],
    ..oracle::ORACLE_EN_VEC
};
