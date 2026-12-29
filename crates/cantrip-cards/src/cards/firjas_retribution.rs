use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 4/4 white Angel Warrior creature token with flying and vigilance." (CR 111.4).
fn an_angel_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ANGEL_WARRIOR, 1)?;
    Ok(())
}

/// The Angels the controller of the chapter has as it resolves (CR 611.2c): permanents with that creature type (CR 612.2), a
/// noncreature Kindred one too.
fn your_angels(g: &mut dyn Game, item: &StackItem) -> Vec<ObjectId> {
    let angel = g.words(item.object).subtype(Subtype::Angel);
    g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(angel)).collect()
}

/// "Until end of turn, Angels you control gain \"{T}: Destroy target creature with power less than this creature's power.\""
fn angels_gain_the_destroy_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.ability.card;
    let angels = your_angels(g, item);
    instruction(g, |g| {
        for angel in angels {
            g.add_effect(item.object, angel, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Target creature with power less than this creature's power" (CR 115.1, 208.1, 608.2b, 608.2h): strictly less, against the
/// Angel's power now, or as it last existed if it has left, as the target is chosen and again as the ability resolves.
fn weaker_than_the_angel(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|p| p < targets::power_or_last_known(q, asker.source)))
}

/// "Angels you control gain double strike until end of turn." (CR 611.2c, 702.4).
fn angels_gain_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let angels = your_angels(g, item);
    instruction(g, |g| {
        for angel in angels {
            g.add_effect(item.object, angel, EffectKind::AddKeywords(Keywords::of(&[Keyword::DoubleStrike])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, an_angel_warrior, "I \u{2014} Create a 4/4 white Angel Warrior creature token with flying and vigilance."),
        chapter(2, angels_gain_the_destroy_ability, "II \u{2014} Until end of turn, Angels you control gain \"{T}: Destroy target creature with power less than this creature's power.\""),
        chapter(3, angels_gain_double_strike, "III \u{2014} Angels you control gain double strike until end of turn."),
    ],
    delayed: &[ability(TAP, effects::destroy_first_target, "{T}: Destroy target creature with power less than this creature's power.")
        .targets(&[target(weaker_than_the_angel)])],
    ..oracle::FIRJAS_RETRIBUTION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL_WARRIOR];
