use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ReturnAttached", "return it from your graveyard to the battlefield attached to that creature?", "", "Return it", "Leave it");

/// "When a creature with mana value 6 or greater enters" (CR 603.6a, 202.3): any player's, its mana value read as it entered.
fn big_creature_enters(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(new).is(CardType::Creature) && q.mana_value(new) >= 6 => {
            Fired::about(Target::Object(new))
        }
        _ => None,
    }
}

/// "You may return this card from your graveyard to the battlefield attached to that creature" (CR 303.4i, 400.7): the Aura
/// enters attached without targeting it. Nothing is asked where it can't (CR 608.2d): of a creature it can't enchant, one that has left
/// the battlefield included, or once the card has left the graveyard.
fn return_attached(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if g.could_enter_attached(item.object, item.controller, creature) && effects::ask_may_this_card(g, item, Purpose::Ask(&ASK))? {
        g.put_onto_battlefield_attached(item.object, item.controller, creature)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        ability(cost("{R}"), effects::attached_creature_gets::<1, 0>, "{R}: Enchanted creature gets +1/+0 until end of turn."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, big_creature_enters),
            return_attached,
            "When a creature with mana value 6 or greater enters, you may return this card from your graveyard to the battlefield attached to that creature.",
        )
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_haste, "Enchanted creature has haste.")],
    ..oracle::DRAGON_BREATH
};
