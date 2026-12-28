use cantrip_api::*;
use cantrip_mechanics::library::exile_top_card_play_this_turn;
use cantrip_mechanics::lands;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever this creature or another nontoken Vampire you control dies" (CR 700.4, 603.10a, 111.7, 205.3m): the shared
/// this-or-another nontoken creature matcher, kept only when the creature that died is a Vampire. The subtype is read as it last
/// was on the battlefield (CR 400.7), so a Vampire that dies still counts. Kalastria Highborn prints the same wording for Vampires.
fn this_or_another_nontoken_vampire_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::this_or_another_nontoken_creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. }
            if q.chars(*old).has_subtype(lands::word(q, me.source, lands::sub(Subtype::Vampire))) =>
        {
            Some(fired)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_vampire_you_control_dies),
            tokens::create_a_treasure,
            "Whenever this creature or another nontoken Vampire you control dies, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        ),
        ability(
            cost("{R}").and(sacrifice(2, filters::artifact)),
            exile_top_card_play_this_turn,
            "{R}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this turn.",
        ),
    ],
    ..oracle::SCION_OF_OPULENCE
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
