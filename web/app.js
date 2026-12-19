const FALLBACK = [
  { id: 1, name: "Myrtle Dell Tower 7 (MD 7)", category: "Residential & Sports", note: "Residential apartment tower inside IQ City on MD Block Rd.", url: "https://cyberia-org.github.io/md7-iq-city/" },
  { id: 2, name: "IQ City Badminton Court", category: "Residential & Sports", note: "Badminton court at Kids Play Area with live 21-point scoreboard.", url: "https://cyberia-org.github.io/iq-city-badminton-court/" },
  { id: 3, name: "IQ City Facility Office", category: "Services", note: "Facility management office and resident helpdesk.", url: "https://cyberia-org.github.io/iq-city-facility-office/" },
  { id: 4, name: "Studio KSHITIJ", category: "Services", note: "Creative studio at Myrtle Croft 2, IQ City MC2.", url: "https://cyberia-org.github.io/studio-kshitij/" },
  { id: 5, name: "Tinku Ambulance Service", category: "Services", note: "24-hour ambulance service on MD Block Rd.", url: "https://cyberia-org.github.io/tinku-ambulance/" },
  { id: 6, name: "Friedwala Durgapur", category: "Dining", note: "Fast food restaurant at Stall No.17, Ariyan Adda, IQ City.", url: "https://cyberia-org.github.io/friedwala-durgapur/" },
  { id: 7, name: "11:11 BISTRO", category: "Dining", note: "Bistro & cafe at Shop No. 9, Mohunbagan Ave near IQ City.", url: "https://cyberia-org.github.io/11-11-bistro/" },
  { id: 8, name: "Saffron Grill", category: "Dining", note: "Multicuisine Mughlai restaurant on Mohunbagan Ave, B-Zone.", url: "https://cyberia-org.github.io/saffron-grill/" },
  { id: 9, name: "Health In A Cup", category: "Dining", note: "Juice shop on Mohunbagan Ave, B-Zone, Durgapur.", url: "https://cyberia-org.github.io/health-in-a-cup/" },
];

let wasm = null;
try {
  wasm = await import("./pkg/complex_wasm.js");
  await wasm.default();
} catch (e) {
  console.info("WASM unavailable, using fallback", e.message);
  wasm = null;
}

const getPlaces = (c) =>
  wasm
    ? JSON.parse(wasm.places_json(c))
    : FALLBACK.filter((p) => c === "All" || p.category === c);

const countEl = document.getElementById("place-count");
if (countEl) {
  countEl.textContent = String(wasm ? wasm.place_count() : FALLBACK.length);
}

const cats = ["All", "Residential & Sports", "Services", "Dining"];
let cur = "All";
const tabs = document.getElementById("tabs");
const grid = document.getElementById("places-grid");

function render() {
  if (!tabs || !grid) return;
  tabs.replaceChildren(
    ...cats.map((c) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = c;
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", String(c === cur));
      b.onclick = () => {
        cur = c;
        render();
      };
      return b;
    })
  );
  grid.replaceChildren(
    ...getPlaces(cur).map((p) => {
      const card = document.createElement("article");
      card.className = "card";
      const top = document.createElement("div");
      top.className = "card-top";
      const h3 = document.createElement("h3");
      h3.textContent = p.name;
      const pill = document.createElement("span");
      pill.className = "pill";
      pill.textContent = p.category;
      top.append(h3, pill);
      const desc = document.createElement("p");
      desc.textContent = p.note;
      const link = document.createElement("a");
      link.href = p.url;
      link.target = "_blank";
      link.rel = "noopener";
      link.textContent = "Open Page →";
      card.append(top, desc, link);
      return card;
    })
  );
}

render();
