use crate::{
    crafts::{Charters, PROOF, REFIT, SIGN},
    map::network,
    navigation::{Grid, Travel},
    rules::*,
    terrain::*,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Arriving,
    Building,
    Waiting,
    Returning,
    Working,
    Delivering,
    Ready,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SiteState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild: Option<crate::realm::Workshop>,
    pub kind: Kind,
    /// Only castles bear a name. The name belongs to the site, so a change
    /// of rank, a new garrison or a different camera cannot change it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// 0 small seat, 1 fortified hall, 2 complete castle.
    #[serde(default)]
    pub rank: u8,
    #[serde(default)]
    pub masons: u32,
    pub at: Point,
    /// Orientation of the foundation. Rerouting carriers cannot turn a house.
    #[serde(default)]
    pub bearing: Option<f32>,
    pub path: Vec<Point>,
    pub travel: u32,
    pub rich: bool,
    /// Only for fishers: percentage of a full catch in the shared water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catch: Option<u32>,
    pub hp: u32,
    pub phase: Phase,
    pub duration: u32,
    pub left: u32,
    pub on: bool,
    pub made: u32,
    /// Mines of the march: the metal of the vein.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vein: Option<usize>,
    /// The one product the player settled on. Otherwise the master decides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub craft: Option<usize>,
    /// The recipe in work, or the finished stages of a great work.
    #[serde(default)]
    pub doing: usize,
    /// All masons are busy elsewhere.
    #[serde(default)]
    pub waits: bool,
    /// Finished deliveries, the time left on the scaffold and the sign.
    #[serde(default)]
    pub loads: u32,
    #[serde(default)]
    pub refit: u32,
    #[serde(default)]
    pub master: bool,
    /// Hunger has driven the family away. They come back for a full table.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
    /// A raided workshop keeps its cargo but cannot work or ship goods.
    #[serde(default)]
    pub disruption: u32,
}

impl SiteState {
    /// An urban home is served from the lane in front of it. Workers
    /// must never cross a shared side wall to reach their destination.
    pub fn door(&self) -> Point {
        if self.kind != Kind::Gable {
            return self.at;
        }
        let (s, c) = self.bearing.unwrap_or_default().sin_cos();
        [self.at[0] + s * 2., self.at[1] + c * 2.]
    }

    /// Where the carriers put down their loads, if this place takes any.
    pub(crate) fn dock(&self) -> Option<Point> {
        match self.kind {
            Kind::Castle if self.at == castle(0) => Some(gate(0)),
            Kind::Castle => Some([self.at[0], self.at[1] + 5.5]),
            Kind::Market => Some(self.at),
            Kind::Barn => {
                let (s, c) = self.bearing.unwrap_or_default().sin_cos();
                Some([self.at[0] + s * 2.4, self.at[1] + c * 2.4])
            }
            _ => None,
        }
    }

    pub fn blocks(&self, p: Point, margin: f32) -> bool {
        if self.kind != Kind::Gable {
            return distance(self.at, p) < self.kind.radius() - margin;
        }
        let (s, c) = self.bearing.unwrap_or_default().sin_cos();
        let x = p[0] - self.at[0];
        let z = p[1] - self.at[1];
        (x * c - z * s).abs() < 1.63 - margin && (x * s + z * c).abs() < 1.52 - margin
    }

    fn new(kind: Kind, at: Point, path: Vec<Point>, rich: bool) -> Self {
        Self {
            kind,
            guild: None,
            name: String::new(),
            rank: if kind == Kind::Castle { 2 } else { 0 },
            masons: 0,
            at,
            bearing: None,
            travel: travel_time(&path, &[]),
            path,
            rich,
            catch: None,
            hp: 120,
            phase: Phase::Ready,
            duration: 1,
            left: 0,
            on: true,
            made: 0,
            vein: None,
            craft: None,
            doing: 0,
            waits: false,
            loads: 0,
            refit: 0,
            master: false,
            gone: false,
            disruption: 0,
        }
    }

    /// The recipe in work. Trades of the short games have none.
    pub fn recipe(&self, march: bool) -> Option<&'static Recipe> {
        if march {
            self.kind.recipes().get(self.vein.unwrap_or(self.doing))
        } else {
            None
        }
    }
    /// Ware and load of the next delivery.
    pub fn yields(&self, march: bool) -> Option<(usize, u32)> {
        if let Some(r) = self.recipe(march) {
            return Some((r.output, r.batch));
        }
        let plan = self.kind.plan();
        plan.output.map(|good| (good, plan.batch))
    }

    pub(crate) fn seat(at: Point, path: Vec<Point>, build: bool, name: &str) -> Self {
        let mut b = Self::new(Kind::Castle, at, path, false);
        b.name = name.to_owned();
        b.rank = 0;
        b.bearing = Some(0.);
        if build {
            b.set(Phase::Arriving, b.travel);
        }
        b
    }

    pub(crate) fn set(&mut self, phase: Phase, ticks: u32) {
        self.phase = phase;
        self.duration = ticks.max(1);
        self.left = self.duration;
    }

    /// Fishers work through ice in winter and longer in crowded waters.
    fn work_time(&self, winter: bool, march: bool, law: &Charters) -> u32 {
        let time = law.time(self.kind, self.master, self.rich);
        self.bench_time(winter, march, law) * time / 100
    }
    fn bench_time(&self, winter: bool, march: bool, law: &Charters) -> u32 {
        if march && let Some(r) = law.recipe(self.kind, self.vein.unwrap_or(self.doing)) {
            // The rarer the deer, the longer the way after them.
            if self.kind == Kind::Hunter {
                return r.work * 100 / self.catch.unwrap_or(100).max(1);
            }
            return if self.rich { r.work * 2 / 3 } else { r.work };
        }
        match self.catch {
            Some(share) => {
                let ticks = self.kind.plan().work * 100 / share.max(1);
                if winter { ticks * 3 / 2 } else { ticks }
            }
            None => work_time(self.kind, self.rich),
        }
    }

    /// Enough good work for the master's sign.
    pub fn ripe(&self) -> bool {
        self.built()
            && !self.master
            && !self.gone
            && self.refit == 0
            && self.disruption == 0
            && self.loads >= PROOF
            && self.kind.guild().is_some()
    }

    pub fn built(&self) -> bool {
        !matches!(self.phase, Phase::Arriving | Phase::Building)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub job: Job,
    #[serde(default)]
    pub recipient: Option<u32>,
    pub left: u32,
    pub duration: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Wall {
    pub id: u32,
    pub kind: Fort,
    pub hp: u32,
    pub a: Point,
    pub b: Point,
    pub open: bool,
    #[serde(default)]
    pub iron: bool,
    #[serde(default)]
    pub cauldron: bool,
    #[serde(default)]
    pub quiet_after: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Town {
    #[serde(default)]
    pub march: bool,
    pub stock: Goods,
    pub buildings: Vec<Option<SiteState>>,
    pub paving: Vec<Vec<Point>>,
    pub walls: Vec<Wall>,
    #[serde(default)]
    pub survey: crate::Survey,
    pub queue: Vec<Task>,
    pub castle: u32,
    #[serde(default)]
    pub under_fire: u32,
    pub infirmary: bool,
    pub keep: bool,
    /// A cauldron of pitch hangs over the castle gate.
    #[serde(default)]
    pub cauldron: bool,
    /// Pay days in a row without enough coins for the watch.
    #[serde(default)]
    pub arrears: u32,
    /// Gangs of masons in the march. Each builds one house at a time.
    #[serde(default)]
    pub gangs: usize,
    pub seals: u32,
    pub envoy: u32,
    pub produced: Goods,
    pub spent: Goods,
    pub homes: u32,
    pub residents: u32,
    /// Meals in a row that did not fill every bowl. Good ones count back.
    #[serde(default)]
    pub hunger: u8,
    /// The letters of the guilds.
    #[serde(default)]
    pub charters: Charters,
    /// Room for each ware, and for coins.
    #[serde(default = "boundless")]
    pub space: u32,
    #[serde(default = "boundless")]
    pub vault: u32,
}
fn boundless() -> u32 {
    LIMIT
}

pub(crate) const STRONGHOLDS: [&str; 2] = ["Hirschfels", "Rotenfels"];

pub(crate) fn valid_name(name: &str) -> bool {
    if !(1..=22).contains(&name.chars().count()) {
        return false;
    }
    let mut word = false;
    for c in name.chars() {
        if c.is_alphabetic() {
            word = true;
        } else if word && matches!(c, ' ' | '-') {
            word = false;
        } else {
            return false;
        }
    }
    word
}

impl Town {
    pub fn home_name(&self) -> &str {
        self.buildings
            .first()
            .and_then(Option::as_ref)
            .map_or("", |b| b.name.as_str())
    }

    pub(crate) fn founding() -> Self {
        let mut t = Self::new(0);
        t.march = true;
        t.gangs = 2;
        t.stock = basic([22, 10, 0, 0, 14, 0, 7]);
        t.buildings = vec![Some(SiteState::seat(
            castle(0),
            vec![gate(0), castle(0)],
            false,
            STRONGHOLDS[0],
        ))];
        t.census(1);
        t
    }
    pub fn new(side: usize) -> Self {
        let map = network();
        let mut town = Self {
            march: false,
            stock: basic([22, 14, 6, 3, 18, 5, 12]),
            buildings: vec![None; map.sites.len()],
            paving: vec![],
            walls: vec![],
            survey: crate::Survey::default(),
            queue: Vec::new(),
            castle: CASTLE_HP,
            under_fire: 0,
            infirmary: false,
            keep: false,
            cauldron: false,
            gangs: 0,
            arrears: 0,
            seals: 0,
            envoy: 0,
            produced: EMPTY,
            spent: EMPTY,
            homes: 0,
            residents: 0,
            hunger: 0,
            charters: Charters::default(),
            space: LIMIT,
            vault: LIMIT,
        };
        for (i, site) in map.sites.iter().enumerate() {
            if let Some(kind) = site.kind {
                let at = mirror([site.x, site.z], side);
                let mut path: Vec<_> = map.routes[i]
                    .nodes
                    .iter()
                    .map(|&n| mirror(map.nodes[n], side))
                    .collect();
                if at != *path.last().unwrap() {
                    path.push(at);
                }
                let mut b = SiteState::new(kind, at, path, site.bonus == Some(kind));
                if kind == Kind::Castle {
                    b.name = STRONGHOLDS[side].to_owned();
                }
                if kind.plan().output.is_some() {
                    let travel = b.travel;
                    b.set(
                        match i % 3 {
                            0 => Phase::Working,
                            1 => Phase::Returning,
                            _ => Phase::Delivering,
                        },
                        if i.is_multiple_of(3) {
                            work_time(kind, b.rich)
                        } else {
                            travel
                        },
                    );
                    b.left = 1 + (i as u32 * 23) % b.duration;
                }
                town.buildings[i] = Some(b);
            }
        }
        town.census(3);
        town
    }
}

fn work_time(kind: Kind, rich: bool) -> u32 {
    let ticks = kind.plan().work;
    if rich { ticks * 2 / 3 } else { ticks }
}

impl Town {
    pub fn max_hp(&self) -> u32 {
        CASTLE_HP + if self.keep { KEEP_GAIN } else { 0 }
    }

    pub fn census(&mut self, army: usize) {
        self.measure();
        let base = 3; // porters on the market square
        self.homes = 10;
        self.residents =
            base + 3 * (army as u32 + self.queue.iter().filter(|q| q.job.recruit()).count() as u32);
        for b in self.buildings.iter().flatten() {
            if self.march && b.kind == Kind::Castle && b.built() {
                self.homes += if b.at == castle(0) { 0 } else { 4 } + u32::from(b.rank) * 2;
            }
            if b.built() {
                self.homes += b.kind.beds();
            }
            if b.guild.is_some() {
                self.residents += 3;
            }
            if b.kind.needs_worker() && !b.gone {
                self.residents += 1;
            }
        }
    }

    /// Barns widen the cellars, the castle guards the coins. A smouldering
    /// barn counts again as soon as the roof is mended.
    pub(crate) fn measure(&mut self) {
        if !self.march {
            return;
        }
        let built = || self.buildings.iter().flatten().filter(|b| b.built());
        let barns = built().filter(|b| b.kind == Kind::Barn && b.disruption == 0);
        self.space = (CELLAR + LOFT * barns.count() as u32).min(LIMIT);
        let rank = built().filter(|b| b.kind == Kind::Castle).map(|b| b.rank);
        self.vault = VAULT[usize::from(rank.max().unwrap_or(0).min(2))];
    }
    pub fn room(&self, good: usize) -> u32 {
        if good == COINS {
            self.vault
        } else {
            self.space
        }
    }
    /// Regular income stops at a full chest. Gifts, booty and refunds pile
    /// up in the yard instead, so nothing that was won is ever lost.
    pub(crate) fn income(&mut self, goods: Goods) -> Goods {
        let mut lost = EMPTY;
        for (good, n) in goods.into_iter().enumerate() {
            let fits = n.min(self.room(good).saturating_sub(self.stock[good]));
            self.stock[good] += fits;
            lost[good] = n - fits;
        }
        lost
    }

    /// Three meals in a row were too small.
    pub fn starving(&self) -> bool {
        self.hunger >= HUNGER[0]
    }

    pub(crate) fn road_limit(&self) -> usize {
        if self.march { 320 } else { 100 }
    }
    pub fn can_send_envoy(&self) -> Result<(), String> {
        match self.seals {
            1 if self.produced[IRON] < 4 => {
                Err("Lasst zuerst vier Eisen aus Eurer Mine liefern.".into())
            }
            2 if self
                .buildings
                .iter()
                .flatten()
                .filter(|b| {
                    b.kind == Kind::Bakery && b.built() && b.on && b.travel > 0 && b.disruption == 0
                })
                .count()
                < 2 =>
            {
                Err("Zwei Backstuben müssen den Markt beliefern.".into())
            }
            _ => Ok(()),
        }
    }

    pub fn pay(&mut self, price: Goods) -> Result<(), String> {
        pay(&mut self.stock, price)?;
        for (i, v) in price.iter().enumerate() {
            self.spent[i] = self.spent[i].saturating_add(*v);
        }
        Ok(())
    }

    /// Has the first castle grown into walls, towers and a gatehouse?
    pub fn stronghold(&self) -> bool {
        let first = self.buildings.first().and_then(Option::as_ref);
        first.is_some_and(|b| b.kind == Kind::Castle && b.rank >= 2)
    }
    pub fn has(&self, kind: Kind) -> bool {
        self.buildings
            .iter()
            .flatten()
            .any(|b| b.kind == kind && b.built())
    }

    pub fn build(
        &mut self,
        kind: Kind,
        at: Point,
        path: Vec<Point>,
        ground: &Ground,
        bearing: f32,
    ) -> Result<usize, String> {
        if !kind.buildable(ground.large()) {
            return Err("Dieses Haus könnt Ihr hier nicht errichten.".into());
        }
        if kind.needs_worker() && self.residents >= self.homes {
            let price = Kind::House.plan_in(self.march).price;
            if self.march && self.stock[STONE] < price[STONE] {
                return Err("Für ein Wohnhaus fehlt Stein.".into());
            }
            if self.march && self.stock[WOOD] < price[WOOD] {
                return Err("Für ein Wohnhaus fehlt Holz.".into());
            }
            return Err("Baut zuerst ein Wohnhaus.".into());
        }
        // The quarry stays open: without its stone there is no way out of a
        // hungry first winter.
        if kind.needs_worker() && !kind.feeds() && kind != Kind::Quarry && self.starving() {
            return Err("In einen hungernden Ort zieht niemand. Sorgt zuerst für Speise.".into());
        }
        let rich = suits(kind, at, ground, bearing)?;
        if kind == Kind::Stable && self.buildings.iter().flatten().any(|b| b.kind == kind) {
            return Err("Ein Marstall versorgt alle Reiter.".into());
        }
        if kind == Kind::Smithy && self.buildings.iter().flatten().any(|b| b.kind == kind) {
            return Err("Eine Schmiede genügt für die ganze Wache.".into());
        }
        if kind == Kind::Barn
            && self
                .buildings
                .iter()
                .flatten()
                .filter(|b| b.kind == kind)
                .count()
                >= BARNS
        {
            return Err("Drei Speicher fassen alles, was die Mark hergibt.".into());
        }
        if kind == Kind::Minster && self.buildings.iter().flatten().any(|b| b.kind == kind) {
            return Err("Ein Münster ist Arbeit genug für ein Leben.".into());
        }
        let vein = if self.march && kind == Kind::Mine {
            Some(ground.vein(at).ok_or("Hier liegt kein Erz.")?)
        } else {
            None
        };
        let slot = self
            .buildings
            .iter()
            .position(Option::is_none)
            .unwrap_or(self.buildings.len());
        if slot >= if ground.large() { 180 } else { 64 } {
            return Err("Das Dorf hat keinen Platz mehr.".into());
        }
        self.pay(kind.plan_in(self.march).price)?;
        // Every mine works a vein. Being near one is no head start here.
        let rich = rich && vein.is_none();
        let mut b = SiteState::new(kind, at, path, rich);
        b.vein = vein;
        b.bearing = Some(bearing);
        b.catch = kind.roams().then_some(100);
        b.travel = travel_time(&b.path, &self.paving);
        b.set(Phase::Arriving, b.travel);
        if slot == self.buildings.len() {
            self.buildings.push(Some(b));
        } else {
            self.buildings[slot] = Some(b);
        }
        Ok(slot)
    }

    /// Work brings skill, and the lord provides the boards.
    pub(crate) fn refine(&mut self, site: usize) -> Result<(), String> {
        let b = self
            .buildings
            .get(site)
            .and_then(Option::as_ref)
            .ok_or("Hier steht kein Gebäude.")?;
        if b.master || b.refit > 0 {
            return Err("Hier hängt das Meisterschild schon oder bald.".into());
        }
        if !b.ripe() {
            return Err(format!(
                "Zum Meister fehlen noch {} Lieferungen.",
                PROOF.saturating_sub(b.loads).max(1)
            ));
        }
        self.pay(SIGN)?;
        self.buildings[site].as_mut().unwrap().refit = REFIT;
        Ok(())
    }

    pub fn demolish(&mut self, site: usize) -> Result<(), String> {
        let b = self
            .buildings
            .get(site)
            .and_then(Option::as_ref)
            .ok_or("Hier steht kein Gebäude.")?;
        if !b.kind.buildable(self.march) {
            return Err("Dieses Gebäude bleibt erhalten.".into());
        }
        if b.guild.is_some() {
            return Err("Entlasst erst die Familie aus dem Bürgereid.".into());
        }
        if b.kind.beds() > 0 && b.built() && self.residents + b.kind.beds() > self.homes {
            return Err("Das Haus wird noch bewohnt.".into());
        }
        if b.kind == Kind::Stable && self.queue.iter().any(|q| q.job == Job::Rider) {
            return Err("Die Reiter holen noch ihre Pferde.".into());
        }
        if b.kind == Kind::Smithy && self.queue.iter().any(|q| q.job.order().forge) {
            return Err("Die Schmiede hat noch Aufträge.".into());
        }
        if b.kind == Kind::Woodcutter
            && self
                .buildings
                .iter()
                .flatten()
                .filter(|s| s.kind == b.kind)
                .count()
                == 1
        {
            return Err("Behaltet wenigstens ein Forsthaus.".into());
        }
        if b.kind == Kind::Drill && self.queue.iter().any(|q| q.job.order().march) {
            return Err("Auf dem Übungsplatz stehen noch Rekruten.".into());
        }
        let refund = b
            .kind
            .plan_in(self.march)
            .price
            .map(|n| if b.built() { n / 2 } else { n });
        for (total, amount) in self.spent.iter_mut().zip(refund) {
            *total = total.saturating_sub(amount);
        }
        credit(&mut self.stock, refund);
        self.buildings[site] = None;
        Ok(())
    }

    pub fn pave(&mut self, path: Vec<Point>) -> Result<(), String> {
        if self.paving.len() >= self.road_limit() {
            return Err("Alle Pflasterer sind am Werk.".into());
        }
        let len = unpaved_length(&path, &self.paving);
        if len <= 0.01 {
            return Err("Der Weg ist schon gepflastert.".into());
        }
        let mut price = EMPTY;
        price[STONE] = (len / 3.).ceil() as u32;
        self.pay(price)?;
        self.paving.push(path);
        for b in self.buildings.iter_mut().flatten() {
            if b.travel > 0 {
                b.travel = travel_time(&b.path, &self.paving);
            }
        }
        Ok(())
    }

    pub fn trade(&mut self, deal: usize) -> Result<(), String> {
        self.exchange(*TRADES[..PLAIN_TRADES].get(deal).ok_or("Kein Angebot.")?)
    }

    pub(crate) fn exchange(&mut self, d: Deal) -> Result<(), String> {
        if (0..WARES).any(|i| d.reward[i] > 0 && self.stock[i] + d.reward[i] > self.room(i)) {
            return Err(if self.march && d.reward[COINS] > 0 {
                "Die Schatzkammer ist voll. Eine größere Burg hat größere Truhen."
            } else if self.march {
                "Die Kammern sind voll. Baut einen Speicher."
            } else {
                "Das Lager ist voll."
            }
            .into());
        }
        self.pay(d.price)?;
        credit(&mut self.stock, d.reward);
        Ok(())
    }

    pub fn order(
        &mut self,
        job: Job,
        army: usize,
        mut shields: usize,
        mut mail: usize,
    ) -> Result<(), String> {
        if self.queue.len() >= 5 {
            return Err("Fünf Aufträge liegen schon beim Meister.".into());
        }
        let mut count = army;
        for task in &self.queue {
            if task.job.recruit() {
                count += 1;
            }
            if task.job == Job::Shield {
                shields += 1;
            }
            if task.job == Job::Mail {
                mail += 1;
            }
        }
        let order = self.charters.order(job, self.march);
        if order.march && !self.march {
            return Err("Diese Kunst kennt man hier noch nicht.".into());
        }
        if order.march && job.recruit() && !job.engine() && !self.has(Kind::Drill) {
            return Err("Baut zuerst einen Übungsplatz.".into());
        }
        if order.forge && !self.has(Kind::Smithy) {
            return Err("Baut zuerst eine Schmiede.".into());
        }
        let busy = self.queue.iter().any(|q| q.job == job);
        match job {
            Job::Rider if !self.has(Kind::Stable) => {
                return Err("Baut zuerst einen Marstall für die Pferde.".into());
            }
            j if j.recruit() && self.starving() => {
                return Err("Mit leerem Magen dient niemand. Sorgt zuerst für Speise.".into());
            }
            j if j.recruit() && self.residents + 3 > self.homes => {
                return Err("Baut ein Wohnhaus für die neuen Wachen.".into());
            }
            j if j.recruit() && count >= self.muster_roll() => {
                return Err("Die Garnison ist voll.".into());
            }
            Job::Shield if shields >= count => {
                return Err("Jede Wache hat schon einen Schild.".into());
            }
            Job::Mail if mail >= count => return Err("Jede Wache hat schon ein Kettenhemd.".into()),
            Job::Infirmary if busy || self.infirmary => {
                return Err("Das Lazarett ist bereits beauftragt.".into());
            }
            Job::Keep if busy || self.keep => {
                return Err("Der Wehrgang steht oder ist in Arbeit.".into());
            }
            // The tower and the hall have a door, but no gatehouse yet.
            Job::Cauldron if !self.stronghold() => {
                return Err("Erst das Torhaus der Steinburg trägt einen Pechkessel.".into());
            }
            Job::Cauldron if busy || self.cauldron => {
                return Err("Der Kessel hängt schon über dem Tor oder ist beim Schmied.".into());
            }
            Job::Repair if self.under_fire > 0 => {
                return Err("Das Tor steht unter Beschuss. Wehrt die Angreifer ab.".into());
            }
            Job::Repair if busy || self.castle == self.max_hp() => {
                return Err("Das Tor ist heil oder wird schon ausgebessert.".into());
            }
            _ => {}
        }
        self.pay(order.price)?;
        self.queue.push(Task {
            job,
            recipient: None,
            left: order.duration,
            duration: order.duration,
        });
        Ok(())
    }

    pub fn cancel(
        &mut self,
        slot: usize,
        army: usize,
        shields: usize,
        mail: usize,
    ) -> Result<(), String> {
        let task = self.queue.get(slot).ok_or("Auftrag nicht gefunden.")?;
        if task.job.recruit() {
            let count = army + self.queue.iter().filter(|q| q.job.recruit()).count() - 1;
            if count < shields + self.queue.iter().filter(|q| q.job == Job::Shield).count()
                || count < mail + self.queue.iter().filter(|q| q.job == Job::Mail).count()
            {
                return Err("Widerruft erst den Auftrag für das Rüstzeug.".into());
            }
        }
        let refund = self.charters.order(task.job, self.march).price;
        self.queue.remove(slot);
        for (total, amount) in self.spent.iter_mut().zip(refund) {
            *total = total.saturating_sub(amount);
        }
        credit(&mut self.stock, refund);
        Ok(())
    }

    /// Largest number of companies the house can lead.
    pub fn muster_roll(&self) -> usize {
        if self.march { MARCH_ARMY } else { MAX_ARMY }
    }

    /// The next piece of work and its cost, if everything needed is there.
    fn choose(&self, b: &SiteState) -> Option<usize> {
        let list = b.kind.recipes();
        let ready = |i: usize| {
            let r = self.charters.recipe(b.kind, i).unwrap();
            self.stock[r.output] + r.batch <= self.room(r.output)
                && r.input.iter().zip(self.stock).all(|(&n, have)| have >= n)
        };
        if let Some(i) = b.vein.or(b.craft) {
            return ready(i).then_some(i);
        }
        (0..list.len())
            .filter(|&i| ready(i) && self.stock[list[i].output] < list[i].enough)
            .min_by_key(|&i| {
                // Of two empty chests the one he did not fill last time.
                let share = self.stock[list[i].output] * 100 / list[i].enough;
                (share, b.made > 0 && i == b.doing, i)
            })
    }

    pub fn tick(
        &mut self,
        tick: u32,
        army: usize,
        finished: &mut Vec<Kind>,
        realm: Option<&crate::realm::Realm>,
    ) -> Option<Task> {
        self.under_fire = self.under_fire.saturating_sub(1);
        self.measure();
        let (space, vault) = (self.space, self.vault);
        let room = |good: usize| if good == COINS { vault } else { space };
        let diet = realm.map(|r| &r.diet);
        if !self.march && tick.is_multiple_of(45 * HZ) {
            let eaten = ((self.residents + army as u32).div_ceil(9)).min(self.stock[BREAD]);
            self.stock[BREAD] -= eaten;
            self.spent[BREAD] += eaten;
        }
        let hungry = !self.march && self.stock[BREAD] == 0;
        let law = self.charters;
        let winter = realm.is_some() && crate::realm::frozen(tick);
        let march = self.march;
        let season = crate::realm::season(tick);
        // Masons finish a house before they begin the next one.
        let mut busy = self
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.phase == Phase::Building && !b.kind.great())
            .count();
        for i in 0..self.buildings.len() {
            let Some(b) = &self.buildings[i] else {
                continue;
            };
            if b.disruption > 0 {
                self.buildings[i].as_mut().unwrap().disruption -= 1;
                continue;
            }
            if b.phase == Phase::Ready || b.travel == 0 || b.gone || b.refit > 0 {
                continue;
            }
            if b.phase == Phase::Working && (!b.on || hungry && tick.is_multiple_of(3)) {
                continue;
            }
            // Nothing to pick in winter, whatever the bailiff says.
            let picked = b.kind.seasons().map(|y| y[season]);
            if b.phase == Phase::Working && picked == Some(0) {
                continue;
            }
            if b.phase == Phase::Working && law.rests(b.kind, season) {
                continue;
            }
            // The master builder keeps his own time.
            if march && b.kind.great() && b.phase == Phase::Building {
                continue;
            }
            let pace = match b.phase {
                Phase::Building if diet.is_some_and(|d| d.masons()) => 2,
                Phase::Returning | Phase::Delivering
                    if tick.is_multiple_of(3) && realm.is_some_and(|r| r.guilds.carts(tick)) =>
                {
                    2
                }
                Phase::Working => realm.map_or(1, |r| r.borough.pace(tick, b.kind)),
                _ => 1,
            };
            let pace = pace.saturating_add_signed(match b.phase {
                Phase::Arriving | Phase::Building => realm.map_or(0, |r| r.favour.arrivals(tick)),
                Phase::Working => realm.map_or(0, |r| r.favour.labour(tick)),
                _ => 0,
            });
            // The weather has its own opinion, but cannot stop finished work.
            let pace = pace.saturating_add_signed(realm.map_or(0, |r| match b.phase {
                Phase::Arriving | Phase::Building => r.sky.masons(),
                Phase::Returning | Phase::Delivering => r.sky.carriers(tick),
                Phase::Working => r.sky.labour(tick, b.kind),
                _ => 0,
            }));
            if b.left > pace {
                self.buildings[i].as_mut().unwrap().left = b.left - pace;
                continue;
            }
            let travel = b.travel;
            let chosen = if march && b.phase == Phase::Waiting && b.on {
                self.choose(b)
            } else {
                None
            };
            let b = self.buildings[i].as_mut().unwrap();
            let plan = b.kind.plan_in(march);
            let batch = if b.kind == Kind::Farm {
                diet.map_or(plan.batch, |d| d.harvest(tick))
            } else {
                picked.unwrap_or_else(|| {
                    let recipe = law
                        .recipe(b.kind, b.vein.unwrap_or(b.doing))
                        .filter(|_| march);
                    let extra = u32::from(b.kind == Kind::Bakery) * law.loaf();
                    recipe.map_or(plan.batch + extra, |r| r.batch)
                })
            };
            match b.phase {
                Phase::Arriving if march && b.kind.great() => {
                    b.set(Phase::Building, 1);
                    b.waits = true;
                }
                Phase::Arriving if march && b.kind != Kind::Castle && busy >= self.gangs => {
                    b.waits = true;
                }
                Phase::Arriving => {
                    b.waits = false;
                    busy += 1;
                    b.set(
                        Phase::Building,
                        if b.kind == Kind::Castle {
                            if march { 60 * HZ } else { 25 * HZ }
                        } else {
                            plan.build
                        },
                    );
                }
                Phase::Building => {
                    finished.push(b.kind);
                    busy = busy.saturating_sub(1);
                    let work = b.work_time(winter, march, &law);
                    b.set(
                        if plan.output.is_none() {
                            Phase::Ready
                        } else if plan.input.is_none() || b.vein.is_some() {
                            Phase::Working
                        } else {
                            Phase::Waiting
                        },
                        work,
                    );
                    if b.phase != Phase::Working {
                        b.left = 0;
                    }
                }
                Phase::Waiting if march && !b.kind.recipes().is_empty() => {
                    let Some(next) = chosen else { continue };
                    b.doing = next;
                    b.set(Phase::Returning, travel);
                    for (good, n) in law
                        .recipe(b.kind, next)
                        .unwrap()
                        .input
                        .into_iter()
                        .enumerate()
                    {
                        self.stock[good] -= n;
                        self.spent[good] += n;
                    }
                }
                Phase::Waiting => {
                    if !b.on
                        || self.stock[plan.output.unwrap()] + batch > room(plan.output.unwrap())
                    {
                        continue;
                    }
                    if let Some(good) = plan.input {
                        if self.stock[good] == 0 {
                            continue;
                        }
                        self.stock[good] -= 1;
                        self.spent[good] += 1;
                    }
                    b.set(Phase::Returning, travel);
                }
                Phase::Returning => b.set(Phase::Working, b.work_time(winter, march, &law)),
                Phase::Working => b.set(Phase::Delivering, travel),
                Phase::Delivering => {
                    let good = b
                        .yields(march)
                        .map_or_else(|| plan.output.unwrap(), |y| y.0);
                    if self.stock[good] + batch <= room(good) {
                        self.stock[good] += batch;
                        b.made += batch;
                        b.loads += 1;
                        if b.kind == Kind::Hunter {
                            b.catch = b.catch.map(|n| {
                                n.saturating_sub(crate::realm::BAG)
                                    .max(crate::realm::SCARCE)
                            });
                        }
                        self.produced[good] += batch;
                        b.set(Phase::Waiting, 1);
                    }
                }
                Phase::Ready => {}
            }
        }
        let order = self.queue.first_mut()?;
        if order.job == Job::Repair && self.under_fire > 0 {
            return None;
        }
        let pace = if diet.is_some_and(|d| d.hammers()) && order.job.order().forge {
            2
        } else {
            1
        };
        order.left = order.left.saturating_sub(pace);
        if order.left == 0 {
            Some(self.queue.remove(0))
        } else {
            None
        }
    }
}

pub fn unpaved_length(path: &[Point], paving: &[Vec<Point>]) -> f32 {
    let mut total = 0.;
    for e in path.windows(2) {
        let d = distance(e[0], e[1]);
        let n = d.ceil().max(1.) as u32;
        for i in 0..n {
            let at = lerp(e[0], e[1], (i as f32 + 0.5) / n as f32);
            if !paving
                .iter()
                .any(|road| road.windows(2).any(|s| segment_dist(at, s[0], s[1]) < 0.7))
            {
                total += d / n as f32;
            }
        }
    }
    total
}

pub fn travel_time(path: &[Point], paving: &[Vec<Point>]) -> u32 {
    let distance: f32 = path.windows(2).map(|p| distance(p[0], p[1])).sum();
    ((distance * 2. + unpaved_length(path, paving)) / 3. / 0.16 - 0.0001)
        .ceil()
        .max(1.) as u32
}

/// What a trade asks of the land around it. Tells whether the work goes
/// faster here than elsewhere.
pub(crate) fn suits(kind: Kind, at: Point, ground: &Ground, bearing: f32) -> Result<bool, String> {
    let rich = match kind {
        Kind::Mine => ground.near(at, ORE, 7),
        Kind::Woodcutter => ground.near(at, WOODS, 5),
        Kind::Quarry => ground.near(at, ROCK, 7),
        Kind::Farm | Kind::Hops | Kind::Sheepfold => ground.near(at, FIELD, 4),
        Kind::Sawmill | Kind::Brewery => ground.near(at, WATER, 7),
        Kind::Vineyard => ground.sunny(at),
        _ => false,
    };
    if kind == Kind::Fisher && !ground.landing(at, bearing) {
        return Err("Der Steg muss aufs Wasser zeigen.".into());
    }
    if kind == Kind::Hunter && !ground.near(at, WOODS, 6) {
        return Err("Jäger brauchen Wald binnen sechs Schritt.".into());
    }
    if kind == Kind::Mine && !rich {
        return Err("Wählt einen Platz binnen sieben Schritt um eine Erzader.".into());
    }
    if kind == Kind::Tannery && !ground.near(at, WATER, 9) {
        return Err(
            "Gerber brauchen Wasser binnen neun Schritt. Die Nachbarn wünschen sich noch mehr davon."
                .into(),
        );
    }
    Ok(rich)
}

pub fn can_place(
    towns: &[Town],
    side: usize,
    ground: &Ground,
    at: Point,
    plot: Option<Kind>,
    frontage: Option<f32>,
) -> Result<(), String> {
    let road = plot.is_none();
    let radius = plot.map_or(0.1, Kind::radius);
    if ground.index(at).is_none() || (!ground.large() && mirror(at, side)[0] + radius > 15.9) {
        return Err("Baut innerhalb Eurer Grenzen.".into());
    }
    if ground.large() {
        // A wall may run along the edge of the building land.
        let fringe = if road { 4. } else { 0. };
        if !towns[side].buildings.iter().flatten().any(|b| {
            b.kind == Kind::Castle
                && b.built()
                && distance(b.at, at) + radius <= crate::realm::radius(b.rank) + fringe
        }) {
            return Err(
                "Baut im Umkreis Eurer Burgen. Eine neue Burg erschließt weiteres Land.".into(),
            );
        }
        if ground.places.iter().any(|p| {
            distance(p.at, at) < p.radius() + radius + 0.25 || distance(p.door(), at) < radius + 0.5
        }) {
            return Err("Lasst dem Ort seine Zufahrt.".into());
        }
        if distance(gate(0), at) < radius + 0.7 {
            return Err("Haltet das Burgtor frei.".into());
        }
        if let Some(name) = ground.croft_at(at, radius + 0.22) {
            return Err(format!("Dieser Acker gehört den Bauern von {name}."));
        }
    }
    let h = ground.level(at);
    // A wall may run right down to the bank, or raiders slip past its end.
    if road && matches!(ground.zone(at), CLIFF | WATER | BRIDGE) {
        return Err("Zu steil oder zu nah am Wasser.".into());
    }
    let soil = if road { 0. } else { radius.max(0.75) };
    for i in ground.area(at, soil) {
        if matches!(ground.biome[i], CLIFF | WATER | BRIDGE) || (ground.cm[i] - h).abs() > 105 {
            return Err(if plot == Some(Kind::Fisher) {
                "Hier fällt das Ufer zu steil ab. Sucht eine flache Stelle."
            } else {
                "Zu steil oder zu nah am Wasser."
            }
            .into());
        }
        if !road && ground.roads[i] {
            return Err("Haltet die Straße frei.".into());
        }
    }
    if plot == Some(Kind::Fisher) {
        if ground.shore(at).is_none() {
            return Err("Die Fischer brauchen Wasser gleich vor der Hütte.".into());
        }
        if h > 140 {
            return Err("Die Böschung ist zu hoch für einen Steg.".into());
        }
    }
    for t in towns {
        for b in t.buildings.iter().flatten() {
            let d = distance(b.at, at);
            if d > radius + b.kind.radius() + 2.1 {
                continue;
            }
            if b.kind == Kind::Gable && distance(b.door(), at) < radius + 0.28 {
                return Err("Lasst die Tür zur Gasse frei.".into());
            }
            if d >= radius + b.kind.radius() {
                continue;
            }
            if let Some(angle) = frontage
                && b.kind == Kind::Gable
            {
                let delta = b.bearing.unwrap_or_default() - angle;
                let (s, c) = angle.sin_cos();
                let dx = at[0] - b.at[0];
                let dz = at[1] - b.at[1];
                let across = (dx * c - dz * s).abs();
                let front = (dx * s + dz * c).abs();
                if delta.sin().abs() < 0.001 && (across >= 2.499 || front >= 2.499) {
                    continue;
                }
            }
            return Err("Zu nah an einem Gebäude.".into());
        }
        if t.walls
            .iter()
            .any(|w| segment_dist(at, w.a, w.b) < radius + 0.2)
        {
            return Err("Hier verläuft bereits eine Mauer.".into());
        }
        let staked = |s: &crate::Stake| segment_dist(at, s.a, s.b) < radius + 0.2;
        if !road && t.survey.stakes.iter().any(staked) {
            return Err("Hier ist schon die Mauer abgesteckt.".into());
        }
        if !road
            && t.paving.iter().any(|route| {
                route
                    .windows(2)
                    .any(|e| segment_dist(at, e[0], e[1]) < radius + 0.2)
            })
        {
            return Err("Haltet den Pflasterweg frei.".into());
        }
    }
    Ok(())
}

/// Every new or abandoned stage changes the catch of its neighbours, on
/// either side of a shared river.
pub fn share_waters(towns: &mut [Town], ground: &Ground) {
    let huts: Vec<_> = towns
        .iter()
        .enumerate()
        .flat_map(|(s, t)| t.buildings.iter().enumerate().map(move |(i, b)| (s, i, b)))
        .filter_map(|(s, i, b)| {
            let b = b.as_ref().filter(|b| b.kind == Kind::Fisher)?;
            Some((s, i, stage(b.at, b.bearing.unwrap_or_default())))
        })
        .collect();
    for (k, &(side, site, at)) in huts.iter().enumerate() {
        let others: Vec<_> = (0..huts.len())
            .filter(|&j| j != k)
            .map(|j| huts[j].2)
            .collect();
        let share = ground.catch(at, &others);
        let b = towns[side].buildings[site].as_mut().unwrap();
        b.catch = Some(share);
        b.rich = share >= 100;
    }
}

pub fn supply_route(
    towns: &[Town],
    side: usize,
    ground: &Ground,
    at: Point,
) -> Result<Vec<Point>, String> {
    let grid = Grid::new(ground, towns, side, Travel::Supply);
    let mut path = from_depot(&grid, &towns[side], side, ground, at).ok_or(if ground.large() {
        "Kein Weg zur Burg. Setzt ein Tor in die Mauer."
    } else {
        "Kein Weg zum Markt. Setzt ein Tor in die Mauer."
    })?;
    if distance(*path.last().unwrap(), at) > 0.8 {
        return Err("Kein freier Zugang.".into());
    }
    *path.last_mut().unwrap() = at;
    Ok(path)
}

pub(crate) fn to_door(
    grid: &Grid,
    town: &Town,
    side: usize,
    g: &Ground,
    door: Point,
) -> Option<Vec<Point>> {
    if !grid.open(door) {
        return None;
    }
    let mut path = from_depot(grid, town, side, g, door)?;
    *path.last_mut()? = door;
    Some(path)
}

pub(crate) fn from_depot(
    grid: &Grid,
    town: &Town,
    side: usize,
    g: &Ground,
    at: Point,
) -> Option<Vec<Point>> {
    if !g.large() {
        return grid.route(square(side), at);
    }
    let mut starts: Vec<Point> = town
        .buildings
        .iter()
        .flatten()
        .filter(|b| b.built())
        .filter_map(SiteState::dock)
        .collect();
    starts.sort_by(|a, b| distance(*a, at).total_cmp(&distance(*b, at)));
    starts.into_iter().find_map(|p| grid.visit(p, at))
}
