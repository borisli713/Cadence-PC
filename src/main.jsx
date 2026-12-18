import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { ErrorBoundary } from './ui';
import { I18nProvider } from './i18n';
import { SeasonalProvider } from './seasonal';
import { ThemeProvider } from './theme';
import { signOutUser } from './auth';
import App from './App';
import './index.css';

createRoot(document.getElementById('root')).render(
  <StrictMode>
    <ThemeProvider>
      <SeasonalProvider>
        <I18nProvider>
          <ErrorBoundary onSignOut={() => void signOutUser()}>
            <App />
          </ErrorBoundary>
        </I18nProvider>
      </SeasonalProvider>
    </ThemeProvider>
  </StrictMode>,
);
