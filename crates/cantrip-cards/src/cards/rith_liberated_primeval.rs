use cantrip_api::history::DamageDealt;
use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

const WARD: AbilityDef = triggers::ward::<2>("Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)");

/// "If a creature or planeswalker an opponent controlled was dealt excess damage this turn" (CR 120.10, 603.4). The recipient is
/// judged by who controlled it as it was dealt the damage: the `from` of its first change of control since, or else its
/// controller now (its last one, if it has left). Only a creature, a planeswalker or a battle can be dealt excess damage, so
/// all but a battle that is neither counts.
fn an_opponents_creature_or_planeswalker_was_dealt_excess_damage(q: &dyn Query, asker: &Asker) -> bool {
    let records = q.history().this_turn();
    records.iter().enumerate().any(|(at, r)| {
        let Some(damage) = DamageDealt::of(&r.event) else { return false };
        let Target::Object(recipient) = damage.target else { return false };
        let chars = q.chars(recipient);
        let controller = records[at..]
            .iter()
            .find_map(|later| match later.event {
                Event::ControlChanged { permanent, from, .. } if permanent == recipient => Some(from),
                _ => None,
            })
            .unwrap_or_else(|| q.controller(recipient));
        damage.recipient_excess > 0
            && controller != asker.controller
            && (!chars.is(CardType::Battle) || chars.is(CardType::Creature) || chars.is(CardType::Planeswalker))
    })
}

/// "Create a 4/4 red Dragon creature token with flying."
fn create_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DRAGON_4_4, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        WARD,
        triggered(
            triggers::YOUR_END_STEP,
            create_a_dragon,
            "At the beginning of your end step, if a creature or planeswalker an opponent controlled was dealt excess damage this turn, create a 4/4 red Dragon creature token with flying.",
        )
        .condition(an_opponents_creature_or_planeswalker_was_dealt_excess_damage),
    ],
    delayed: &[WARD],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dragon) }>,
        statics::grant_delayed_ability,
        "Other Dragons you control have ward {2}.",
    )],
    ..oracle::RITH_LIBERATED_PRIMEVAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_4_4];
