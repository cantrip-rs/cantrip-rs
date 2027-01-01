use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player sacrifices a nontoken creature" (CR 701.21a, 603.10a, 111.7): read as it was when it left, Fumulus itself too.
fn a_player_sacrifices_a_nontoken_creature(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::sacrificed(event)?;
    (!q.obj(old).token && q.chars(old).is(CardType::Creature)).then_some(()).and(Fired::PLAIN)
}

/// "An Insect, Leech, Slug, or Worm you control attacks" (CR 508.1, 603.2): each such attacker, the types read through the words of
/// the text (CR 612.2).
fn your_insect_leech_slug_or_worm_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = *event else { return None };
    let words = q.words(me.source);
    let kinds = [Subtype::Insect, Subtype::Leech, Subtype::Slug, Subtype::Worm];
    (q.controller(attacker) == me.controller && kinds.into_iter().any(|s| q.chars(attacker).has_subtype(words.subtype(s))))
        .then_some(Target::Object(attacker))
        .and_then(Fired::about)
}

fn create_a_flying_insect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BLACK_FLYING_INSECT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_player_sacrifices_a_nontoken_creature),
            create_a_flying_insect,
            "Whenever a player sacrifices a nontoken creature, create a 1/1 black Insect creature token with flying.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, your_insect_leech_slug_or_worm_attacks),
            effects::defending_player_of_attacker_loses_1_you_gain_1,
            "Whenever an Insect, Leech, Slug, or Worm you control attacks, defending player loses 1 life and you gain 1 life.",
        ),
    ],
    ..oracle::FUMULUS_THE_INFESTATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_FLYING_INSECT];
