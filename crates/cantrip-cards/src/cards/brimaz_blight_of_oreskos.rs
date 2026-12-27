use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// Whether `spell` is a Phyrexian creature spell or an artifact creature spell, as it was cast (CR 601.2i). "Phyrexian" is a word
/// of Brimaz's text (CR 612), so it is read through the card's words.
fn phyrexian_or_artifact_creature_spell(q: &dyn Query, source: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature) && (chars.has_subtype(q.words(source).subtype(Subtype::Phyrexian)) || chars.is(CardType::Artifact))
}

/// "Whenever you cast a Phyrexian creature or artifact creature spell" (CR 603.2): such a spell its controller casts. The spell
/// rides along as the trigger's subject.
fn phyrexian_or_artifact_creature_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player != me.controller || !phyrexian_or_artifact_creature_spell(q, me.source, &q.chars(*spell)) {
        return None;
    }
    Fired::about(Target::Object(*spell))
}

/// "Incubate X, where X is that spell's mana value" (CR 701.53a, 608.2c): X is the spell's mana value as the trigger resolves.
fn incubate_the_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    tokens::incubate(g, item.controller, x)
}

/// "If a Phyrexian died under your control this turn" (CR 603.4, 700.4): any Phyrexian permanent the ability's controller controlled that
/// was put into a graveyard from the battlefield this turn, a token included, as it last was there (CR 608.2h).
fn a_phyrexian_died_under_your_control_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let phyrexian = q.words(asker.source).subtype(Subtype::Phyrexian);
    q.history()
        .select(EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).to(ZoneKind::Graveyard).this_turn())
        .any(|r| {
            matches!(r.event, Event::ZoneChange { old, .. }
                if q.obj(old).controller == asker.controller && q.state().last_known(old).is_some_and(|l| l.subtypes.has(phyrexian)))
        })
}

/// "Proliferate" (CR 701.34a): the controller chooses permanents and players with counters to get another of each kind.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, phyrexian_or_artifact_creature_spell_you_cast),
            incubate_the_spells_mana_value,
            "Whenever you cast a Phyrexian creature or artifact creature spell, incubate X, where X is that spell's mana value. (Create an Incubator token with X +1/+1 counters on it and \"{2}: Transform this token.\" It transforms into a 0/0 Phyrexian artifact creature.)",
        ),
        triggered(
            triggers::EACH_END_STEP,
            proliferate,
            "At the beginning of each end step, if a Phyrexian died under your control this turn, proliferate.",
        )
        .condition(a_phyrexian_died_under_your_control_this_turn),
    ],
    ..oracle::BRIMAZ_BLIGHT_OF_ORESKOS
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
