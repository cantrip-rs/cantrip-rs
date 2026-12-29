//! "Loses protection" and "loses ward" (`EffectKind::LoseProtection`, `EffectKind::LoseWard`, CR 613.1f): every quality and every cost,
//! printed or given, at the effect's timestamp (CR 613.7), and nothing else.

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// Protection from black, ward {1} and an ability of its own.
static KNIGHT: CardDef = CardDef {
    name: "Lose Test Knight",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    protection: ColorSet::of(Color::Black),
    abilities: &[intrinsic::ward::<1>("Ward {1}"), ability(cost("{T}"), nothing, "{T}: Nothing.")],
    ..CardDef::BLANK
};
/// Gives another ward.
static GIVER: CardDef = CardDef {
    name: "Lose Test Giver",
    types: TypeSet::of(&[CardType::Artifact]),
    delayed: &[intrinsic::ward::<2>("Ward {2}")],
    ..CardDef::BLANK
};

struct Board {
    g: Game,
    knight: ObjectId,
    giver: ObjectId,
}

impl Board {
    fn new() -> Board {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&KNIGHT, &GIVER])));
        let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&GIVER); 10]; 2], ..Default::default() });
        let mut put = |def| {
            let id = g.state.push_obj(Obj::new(table.id_of(def), YOU, Zone::BATTLEFIELD));
            g.state.zone_push(Zone::BATTLEFIELD, id);
            id
        };
        let (knight, giver) = (put(&KNIGHT), put(&GIVER));
        g.state.see_statics();
        Board { g, knight, giver }
    }

    fn effect(&mut self, kind: EffectKind) {
        let mut cx = Cx { g: &mut self.g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_effect(&mut cx, self.giver, self.knight, kind, Duration::EndOfTurn);
    }

    fn chars(&self) -> Chars {
        self.g.chars(self.knight)
    }

    fn wards(&self) -> usize {
        self.chars().abilities().filter(|&a| matches!(self.g.cards.ability(a), AbilityDef::Triggered(t) if t.ward)).count()
    }
}

/// Protection from every quality goes, whoever gave it, and ward and flying stay; protection given afterwards is had.
#[test]
fn protection_from_every_quality_is_lost_and_later_protection_is_kept() {
    let mut b = Board::new();
    for kind in [
        EffectKind::ProtectionFromTypes(TypeSet::of(&[CardType::Creature])),
        EffectKind::ProtectionFromSubtype(Subtype::Dragon),
        EffectKind::ProtectionFromManaValues(ManaValueSet::at_least(3)),
        EffectKind::ProtectionFromPlayer(PlayerId(1)),
        EffectKind::ProtectionFromEverything,
    ] {
        b.effect(kind);
    }
    assert!(b.chars().protection.has(Color::Black) && b.chars().protection_everything);
    b.effect(EffectKind::LoseProtection);
    assert!(!b.chars().has_protection());
    assert!(b.chars().has(Keyword::Flying));
    assert_eq!(b.wards(), 1);
    b.effect(EffectKind::Protection(ColorSet::of(Color::Red)));
    assert_eq!(b.chars().protection, ColorSet::of(Color::Red), "and black does not come back");
}

/// Every ward goes, printed and given, whatever it costs; its other abilities and its protection stay; ward given afterwards is had.
#[test]
fn every_ward_is_lost_and_later_ward_is_kept() {
    let mut b = Board::new();
    let ward_two = AbilityRef::delayed(b.g.cards.id_of(&GIVER), 0);
    b.effect(EffectKind::AddAbility(ward_two));
    assert_eq!(b.wards(), 2);
    b.effect(EffectKind::LoseWard);
    assert_eq!(b.wards(), 0);
    let left: Vec<AbilityRef> = b.chars().abilities().collect();
    assert_eq!(left, [AbilityRef { card: b.g.cards.id_of(&KNIGHT), index: 1 }]);
    assert!(b.chars().protection.has(Color::Black));
    b.effect(EffectKind::AddAbility(ward_two));
    assert_eq!(b.wards(), 1);
}
