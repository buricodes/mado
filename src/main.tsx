import { createRoot } from 'react-dom/client';
import './app/fonts.css';
import './app/base.css';
import './app/app.css';
import './shared/controls.css';
import { App } from './app/App';

createRoot(document.getElementById('root')!).render(<App />);
