use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this enchantment or a legendary creature you control enters" (CR 603.6a).
fn this_or_a_legendary_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && (*new == me.source || {
                    let chars = q.chars(*new);
                    chars.is(CardType::Creature) && chars.supertypes.legendary && q.controller(*new) == me.controller
                }) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

const FOODS: select::Selection = select::Selection::of(select::ANY_NUMBER, &[select::subtype_card(Subtype::Food)]).called("Food");

/// "You may sacrifice X Foods. When you do, ..." (CR 107.3, 701.21a, 603.12): any number of Food permanents, chosen as this resolves
/// and sacrificed together; the reflexive ability counts them, and none sacrificed triggers nothing.
fn sacrifice_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, FOODS)?;
    if !sacrificed.is_empty() {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None, sacrificed.count());
    }
    Ok(())
}

/// "Up to X target attacking creatures each get +3/+3 and gain trample and indestructible until end of turn." (CR 611.2a, 608.2b)
fn pump_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain_keywords(g, item, 3, 3, &[Keyword::Trample, Keyword::Indestructible])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_a_legendary_creature_you_control_enters),
            tokens::create_a_food_token,
            "Whenever this enchantment or a legendary creature you control enters, create a Food token.",
        ),
        triggered(
            triggers::YOU_ATTACK,
            sacrifice_foods,
            "Whenever you attack, you may sacrifice X Foods. When you do, up to X target attacking creatures each get +3/+3 and gain trample and indestructible until end of turn.",
        ),
    ],
    delayed: &[delayed_trigger(pump_attackers, "When you do, up to X target attacking creatures each get +3/+3 and gain trample and indestructible until end of turn.")
        .targets(&[targets::ATTACKING_CREATURE.between(0, TargetSpec::COUNTED)])],
    ..oracle::CAMPSITE_CUISINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
