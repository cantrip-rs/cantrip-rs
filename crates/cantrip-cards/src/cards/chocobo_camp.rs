use cantrip_api::*;
use cantrip_mechanics::{lands, next_creature_counter, tokens};
use cantrip_oracle as oracle;

/// "{T}: Add {G}. When you next cast a Bird creature spell this turn, it enters with an additional +1/+1 counter on it." (CR 605.1a,
/// 603.7b): adding the mana and setting up the delayed ability are one resolution of a mana ability, once for each activation.
fn add_green_and_watch_for_a_bird(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::G, 1);
    let this = g.card_id(&CARD);
    g.delayed_trigger(DelayedWhen::NextThisTurn, asker.source, asker.controller, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

/// "When you next cast a Bird creature spell this turn" (CR 601.2i): a creature spell that is a Bird as it stands on the stack,
/// "Bird" read through the words of this land's text (CR 612.2).
fn you_cast_a_bird_creature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            let chars = q.chars(*spell);
            (chars.is(CardType::Creature) && chars.has_subtype(q.words(me.source).subtype(Subtype::Bird))).then(|| Fired::about(Target::Object(*spell))).flatten()
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_tapped_unless_you_control_a_legendary_creature),
    abilities: &[
        mana_ability(
            TAP,
            add(Mana::G).by(add_green_and_watch_for_a_bird),
            "{T}: Add {G}. When you next cast a Bird creature spell this turn, it enters with an additional +1/+1 counter on it.",
        ),
        ability(
            cost("{2}{G}{G}, {T}"),
            tokens::create_a_landfall_bird,
            "{2}{G}{G}, {T}: Create a 2/2 green Bird creature token with \"Whenever a land you control enters, this token gets +1/+0 until end of turn.\"",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_bird_creature_spell),
        next_creature_counter::give_the_spell_a_counter,
        "When you next cast a Bird creature spell this turn, it enters with an additional +1/+1 counter on it.",
    )],
    granted_replacements: &[next_creature_counter::ENTERS_WITH_A_COUNTER.text("it enters with an additional +1/+1 counter on it.")],
    ..oracle::CHOCOBO_CAMP
};

pub static EXTRA: &[&CardDef] = &[&tokens::LANDFALL_BIRD];
