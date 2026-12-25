use cantrip_api::*;
use cantrip_mechanics::{effects, mana, statics, targets};
use cantrip_oracle as oracle;

/// "Each creature you control with a mana ability" (CR 605.1, 613.4c): judged on the abilities the earlier layers left it, so a creature
/// that gained a mana ability counts and one that lost all its abilities doesn't. Raggadragga counts itself once it has one.
fn your_creatures_with_a_mana_ability(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && mana::has_a_mana_ability(q.cards(), so_far)
}

/// "Whenever a creature you control with a mana ability attacks" (CR 508.1m, 603.2): once for each such attacker, about that attacker.
fn your_creature_with_a_mana_ability_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. }
            if q.controller(*attacker) == me.controller && mana::has_a_mana_ability(q.card_table(), &q.chars(*attacker)) =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Untap it." (CR 701.26b): the attacker, still attacking; nothing if it has left the battlefield.
fn untap_the_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(attacker) = item.subject.object() {
        g.untap(attacker);
    }
    Ok(())
}

/// "Whenever you cast a spell, if at least seven mana was spent to cast it" (CR 601.2h, 601.2i, 603.4): all the mana paid for the
/// spell, additional costs too. What was spent does not change afterwards, so it is asked once, as the ability triggers.
fn you_cast_a_spell_with_seven_mana_spent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, spell, .. } if *player == me.controller && q.obj(*spell).spent.total() >= 7 => Fired::PLAIN,
        _ => None,
    }
}

/// "Untap target creature. It gets +7/+7 and gains trample until end of turn." (CR 608.2c, 611.2a, 701.26b).
fn untap_and_give_seven_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_targets(g, item)?;
    g.end_sentence();
    effects::target_creature_gets_and_gains_trample::<7, 7>(g, item)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_with_a_mana_ability,
        statics::plus_pt::<2, 2>,
        "Each creature you control with a mana ability gets +2/+2.",
    )],
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, your_creature_with_a_mana_ability_attacks),
            untap_the_attacker,
            "Whenever a creature you control with a mana ability attacks, untap it.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_with_seven_mana_spent),
            untap_and_give_seven_and_trample,
            "Whenever you cast a spell, if at least seven mana was spent to cast it, untap target creature. It gets +7/+7 and gains trample until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::RAGGADRAGGA_GOREGUTS_BOSS
};
