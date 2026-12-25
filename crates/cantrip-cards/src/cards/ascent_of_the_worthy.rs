use cantrip_api::*;
use cantrip_mechanics::{choose, redirection, select, targets};
use cantrip_oracle as oracle;

/// Damage to a creature you control as it would be dealt (CR 109.5), so one that came later counts; damage to the chosen creature
/// itself stays where it is.
fn to_your_other_creatures(q: &dyn Query, asker: &Asker, chosen: ObjectId, proposal: &Proposal) -> bool {
    redirection::to_you_or_your_other_permanents(q, asker, chosen, proposal)
        && matches!(proposal, Proposal::Damage(d) if d.target.object().is_some_and(|id| q.chars(id).is(CardType::Creature)))
}

/// I, II: the creature is chosen as the ability resolves, no target (CR 608.2d); with none there is nothing to deal the damage to. The
/// redirection lasts until your next turn begins (CR 611.2a, 614.9).
fn choose_a_shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yours: Vec<ObjectId> = g.state().battlefield().iter().copied()
        .filter(|&id| g.controller(id) == item.controller && g.chars(id).is(CardType::Creature))
        .collect();
    let rule = select::creature_permanents(select::exactly(1));
    if let Some(&chosen) = choose::select(g, item.controller, item.object, Purpose::Choose, yours, rule)?.first() {
        let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::Object(chosen), value: 0 };
        g.add_effect(item.object, chosen, kind, Duration::UntilNextTurnOf(item.controller));
    }
    Ok(())
}

/// "That creature is an Angel Warrior in addition to its other types" (CR 611.2e, 205.1b): it "will enter the battlefield as a
/// flying Angel Warrior" (2021-02-05), the two types read through this Saga's words (CR 612.1).
static AS_AN_ANGEL_WARRIOR: EntersAs = EntersAs { subtypes: &[Subtype::Angel, Subtype::Warrior], ..EntersAs::NONE };

/// III: the card enters with the counter (CR 122.6, 614.1c).
fn ascend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_all_onto_battlefield_becoming(&[(card, item.controller)], item, &AS_AN_ANGEL_WARRIOR, &[(CounterKind::Flying, 1)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, choose_a_shield, "I, II \u{2014} Choose a creature you control. Until your next turn, all damage that would be dealt to creatures you control is dealt to that creature instead."),
        chapter(2, choose_a_shield, "I, II \u{2014} Choose a creature you control. Until your next turn, all damage that would be dealt to creatures you control is dealt to that creature instead."),
        chapter(3, ascend, "III \u{2014} Return target creature card from your graveyard to the battlefield with a flying counter on it. That creature is an Angel Warrior in addition to its other types.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    granted_replacements: &[redirection::all_damage(to_your_other_creatures,
        "Until your next turn, all damage that would be dealt to creatures you control is dealt to that creature instead.")],
    ..oracle::ASCENT_OF_THE_WORTHY
};
