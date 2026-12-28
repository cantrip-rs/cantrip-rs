use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::lands;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_oracle as oracle;

/// "Whenever a Dwarf you control deals combat damage to a player or battle" (CR 510.2, 603.2c, 310.9b): one combat damage event
/// from a creature a Dwarf you control, as it is now, dealt to a player or to a battle. Each such event is its own trigger, so two
/// Dwarves hitting make two batches of Treasure. "Dwarf" is a word of Thorin's text (CR 612).
fn dwarf_you_control_deals_combat_damage_to_player_or_battle(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target, amount, kind, .. }
            if kind.is_combat()
                && *amount > 0
                && q.controller(*from) == me.controller
                && q.chars(*from).has_subtype(lands::word(q, me.source, lands::sub(Subtype::Dwarf))) =>
        {
            match target {
                Target::Player(p) => Fired::about(Target::Player(*p)),
                Target::Object(b) if q.chars(*b).is(CardType::Battle) => Fired::about(Target::Object(*b)),
                _ => None,
            }
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, dwarf_you_control_deals_combat_damage_to_player_or_battle),
            tokens::create_two_treasures,
            "Whenever a Dwarf you control deals combat damage to a player or battle, create two Treasure tokens. (They're artifacts with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        ),
        ability(
            cost("{10}"),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>,
            "{10}: Creatures you control gain double strike until end of turn.",
        ),
    ],
    ..oracle::THORIN_COMPANYS_LEADER
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
